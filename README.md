# Git Emoji Lint for OpenIDEA

在 OpenIDEA 的 Git 提交消息工具栏选择 Emoji 模板，生成 `feat✨: ` 之类的前缀。基于 [GitEmojiForJetbrains](https://github.com/azmiao/GitEmojiForJetbrains) 移植，与 JetBrains 版独立发布。

## 安装与使用

1. 使用 OpenIDEA **0.1.58 或更高版本**（插件需要 1.21 系列或兼容的后续 1.x 插件 API）。从 [Releases](https://github.com/azmiao/GitEmojiForOpenIDEA/releases/latest) 下载 `.oiplugin`。
2. 在 **设置 → 插件 → 齿轮 → 从插件包文件安装…** 选择文件。从 v1.0.0 起，正式包由发布者 `azmiao` 签名。
3. 打开受信任的 Git 项目，在 **提交** 窗口或对话框中点击消息编辑器上方的 Emoji 按钮，选择模板。

默认只替换已经识别的前缀，保留多行正文。例如 `feat✨: 修复登录` 切到 `fix` 后变成 `fix🐛: 修复登录`。在 **设置 → 插件 → Git Emoji Lint → 提交模板** 可增删改 18 个默认模板、自定义前缀格式，以及关闭「保留已输入的正文」。格式支持 `${type}`、`${emoji}`、`${name}`、`${description}`。

`vcs.read` 用于读取当前草稿和识别旧前缀；`vcs.write` 只用于回填草稿消息，不暂存文件或执行提交。OpenIDEA 读取草稿时会保存纳入提交的文件；弹窗期间草稿发生变化时，插件不会覆盖新内容。光标和选区由 OpenIDEA 管理。

## 开发与发布

需要 [rustup](https://rustup.rs/) 和 OpenIDEA `v0.1.58` 对应的 [`openidea-plugin` 工具](https://openidea.sh/zh/plugins/quickstart)。

```sh
cargo test --locked
openidea-plugin build
openidea-plugin pack
```

推送 `main` 或提交 PR 会运行测试，并在 GitHub Actions 上传供测试使用的未签名包和 SHA-256。

正式发布时同步更新 `Cargo.toml`、`plugin.toml` 和 `Cargo.lock` 中的项目版本，提交后推送对应的 `vX.Y.Z` 标签。发布任务从 `openidea-release` 环境读取 `OPENIDEA_SIGNING_KEY`（secret）和 `OPENIDEA_PUBLISHER_PUBLIC_KEY`（variable），校验签名和安装包后上传到 GitHub Releases。缺少密钥或签名与公钥不匹配时不发布。不要将私钥提交到 Git。

发布到 OpenIDEA 内置市场还需向 [社区登记仓库](https://github.com/l0ng-ai/openidea-plugins) 提交 PR，登记已签名安装包的下载 URL 和 SHA-256。由维护者审核合并，索引更新后才会在 IDE 内显示。

## 许可证

[MIT](LICENSE)。
