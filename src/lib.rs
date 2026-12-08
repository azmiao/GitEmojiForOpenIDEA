use openidea_plugin::{CommitDraft, Error, Invocation, PickItem, Plugin, host, register_plugin};
use serde::Deserialize;

const DEFAULT_FORMAT: &str = "${type}${emoji}: ";

#[derive(Default, Deserialize)]
#[serde(default)]
struct Template {
    emoji: String,
    #[serde(rename = "type")]
    kind: String,
    name: String,
    description: String,
}

impl Template {
    fn render(&self, format: &str, output: &mut String) {
        let fields = [
            ("type}", self.kind.as_str()),
            ("emoji}", self.emoji.as_str()),
            ("name}", self.name.as_str()),
            ("description}", self.description.as_str()),
        ];
        let mut rest = format;
        while let Some((literal, tail)) = rest.split_once("${") {
            output.push_str(literal);
            if let Some((after, value)) = fields
                .iter()
                .find_map(|&(key, value)| tail.strip_prefix(key).map(|after| (after, value)))
            {
                output.push_str(value);
                rest = after;
            } else {
                output.push_str("${");
                rest = tail;
            }
        }
        output.push_str(rest);
    }
}

struct Settings {
    format: String,
    preserve_body: bool,
    templates: Vec<Template>,
}

impl Settings {
    fn load() -> Result<Self, Error> {
        let rows = host::setting("templates").ok_or("Commit templates setting is not available")?;
        Ok(Self {
            format: host::setting_string("formatTemplate")
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| DEFAULT_FORMAT.into()),
            preserve_body: host::setting_bool("preserveExistingText").unwrap_or(true),
            templates: serde_json::from_str(&rows)
                .map_err(|err| Error::Invalid(err.to_string()))?,
        })
    }

    fn apply(&self, template: &Template, draft: &CommitDraft) -> Result<(), Error> {
        let mut message = String::with_capacity(self.format.len());
        template.render(&self.format, &mut message);
        if self.preserve_body && !draft.message.is_empty() {
            let mut candidate = String::with_capacity(self.format.len());
            let mut longest = 0;
            for template in &self.templates {
                candidate.clear();
                template.render(&self.format, &mut candidate);
                if candidate.len() > longest && draft.message.starts_with(&candidate) {
                    longest = candidate.len();
                }
            }
            message.push_str(&draft.message[longest..]);
        }
        if message != draft.message {
            host::set_commit_message(draft.revision, &message)?;
        }
        Ok(())
    }
}

#[derive(Default)]
struct GitEmojiLint;

impl Plugin for GitEmojiLint {
    fn run_command(
        &mut self,
        id: &str,
        _ctx: &Invocation,
        _arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        if id != "insert-prefix" {
            return Err(Error::NotFound(id.into()));
        }

        let chinese = host::locale().starts_with("zh");
        let text = |en: &'static str, zh: &'static str| if chinese { zh } else { en };
        let settings = Settings::load()?;
        if settings.templates.is_empty() {
            return Ok(Some(
                text(
                    "Add a template in Settings → Plugins → Git Emoji Lint.",
                    "请在设置 → 插件 → Git Emoji Lint 中添加模板。",
                )
                .into(),
            ));
        }

        let draft = host::pending_commit()?.ok_or_else(|| {
            Error::Invalid(
                text(
                    "Open a Git project to use this action.",
                    "请先打开 Git 项目。",
                )
                .into(),
            )
        })?;
        let items: Vec<_> = settings
            .templates
            .iter()
            .enumerate()
            .map(|(index, template)| PickItem {
                key: index.to_string(),
                label: format!("{} {} — {}", template.emoji, template.kind, template.name),
                description: (!template.description.is_empty())
                    .then(|| template.description.clone()),
            })
            .collect();
        let Some(choice) = host::pick(text("Choose a commit template", "选择提交模板"), &items)?
        else {
            return Ok(None);
        };
        let template = choice
            .parse::<usize>()
            .ok()
            .and_then(|index| settings.templates.get(index))
            .ok_or_else(|| Error::Invalid("Unknown commit template".into()))?;
        match settings.apply(template, &draft) {
            Err(Error::Stale) => Err(text(
                "The commit draft changed. Choose a template again.",
                "提交草稿已变更，请重新选择模板。",
            )
            .into()),
            other => other.map(|()| None),
        }
    }
}

register_plugin!(GitEmojiLint);

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::mock::MockHost;

    fn fixture(message: &str) -> MockHost {
        let host = MockHost::install().with_capabilities(&["vcs.read", "vcs.write"]);
        let schema: serde_json::Value =
            serde_json::from_str(include_str!("../settings.schema.json")).unwrap();
        for key in ["formatTemplate", "preserveExistingText", "templates"] {
            host.set_setting(key, &schema["properties"][key]["default"].to_string());
        }
        host.set_commit_draft(Some(CommitDraft {
            message: message.into(),
            ..CommitDraft::default()
        }));
        host
    }

    fn select(host: &MockHost, key: &str) {
        host.answer_next_prompt(Some(&[key]));
        GitEmojiLint
            .run_command("insert-prefix", &host.invocation(), None)
            .unwrap();
    }

    #[test]
    fn prepends_to_plain_message_then_replaces_only_the_prefix() {
        let host = fixture("修复登录\r\n\r\n保留正文\n  保留缩进");
        select(&host, "0");
        assert_eq!(
            host.commit_draft().unwrap().message,
            "feat✨: 修复登录\r\n\r\n保留正文\n  保留缩进"
        );
        select(&host, "1");
        assert_eq!(
            host.commit_draft().unwrap().message,
            "fix🐛: 修复登录\r\n\r\n保留正文\n  保留缩进"
        );
    }

    #[test]
    fn matches_longest_custom_prefix_and_leaves_unknown_tokens_literal() {
        let host = fixture("feat正文");
        host.set_setting(
            "templates",
            r#"[{"type":"f"},{"type":"feat"},{"type":"🐛fix","emoji":"🐛","name":"${type}","description":"缺陷"}]"#,
        );
        host.set_setting(
            "formatTemplate",
            r#""${type}${emoji}${name}${description}""#,
        );
        select(&host, "2");
        assert_eq!(
            host.commit_draft().unwrap().message,
            "🐛fix🐛${type}缺陷正文"
        );

        host.set_setting("formatTemplate", r#""${type}${unknown}: ""#);
        host.edit_commit_message("feat${unknown}: 正文");
        select(&host, "2");
        assert_eq!(
            host.commit_draft().unwrap().message,
            "🐛fix${unknown}: 正文"
        );
    }

    #[test]
    fn disabling_preservation_replaces_the_entire_message() {
        let host = fixture("已有标题\n详细内容");
        host.set_setting("preserveExistingText", "false");
        host.set_setting("formatTemplate", r#""   ""#);
        select(&host, "1");
        assert_eq!(host.commit_draft().unwrap().message, "fix🐛: ");
    }

    #[test]
    fn cancelling_the_picker_leaves_the_draft_unmodified() {
        let host = fixture("feat✨: 标题\n正文");
        let before = host.commit_draft();
        host.answer_next_prompt(None);
        GitEmojiLint
            .run_command("insert-prefix", &host.invocation(), None)
            .unwrap();
        assert_eq!(host.commit_draft(), before);
    }

    #[test]
    fn empty_template_list_does_not_reset_settings_or_edit_the_draft() {
        let host = fixture("已有内容");
        host.set_setting("templates", "[]");
        host.answer_next_prompt(Some(&["0"]));
        GitEmojiLint
            .run_command("insert-prefix", &host.invocation(), None)
            .unwrap();
        assert_eq!(host.commit_draft().unwrap().message, "已有内容");
    }

    #[test]
    fn stale_revision_does_not_overwrite_new_user_text() {
        let host = fixture("feat✨: 标题");
        let draft = host.commit_draft().unwrap();
        let settings = Settings::load().unwrap();
        host.edit_commit_message("feat✨: 标题\n用户刚输入的正文");
        assert_eq!(
            settings.apply(&settings.templates[1], &draft),
            Err(Error::Stale)
        );
        assert_eq!(
            host.commit_draft().unwrap().message,
            "feat✨: 标题\n用户刚输入的正文"
        );
    }
}
