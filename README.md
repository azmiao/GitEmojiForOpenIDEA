# Git Emoji Lint for OpenIDEA

在 OpenIDEA 的 Git 提交消息工具栏选择 Emoji 模板，生成 `feat✨: ` 之类的前缀。基于 [GitEmojiForJetbrains](https://github.com/azmiao/GitEmojiForJetbrains) 移植，与 JetBrains 版独立发布。

## 安装与使用

1. 使用 OpenIDEA **0.1.58 或更高版本**（插件需要 1.21 系列或兼容的后续 1.x 插件 API）。从 [Releases](https://github.com/azmiao/GitEmojiForOpenIDEA/releases/latest) 下载 `.oiplugin`。
2. 在 **设置 → 插件 → 齿轮 → 从插件包文件安装…** 选择文件。GitHub 下载的包未签名；确认来源后授权读取 Git 草稿和写入提交消息。
3. 打开受信任的 Git 项目，在 **提交** 窗口或对话框中点击消息编辑器上方的 Emoji 按钮，选择模板。

默认只替换已经识别的前缀，保留多行正文。例如 `feat✨: 修复登录` 切到 `fix` 后变成 `fix🐛: 修复登录`。在 **设置 → 插件 → Git Emoji Lint → 提交模板** 可增删改 18 个默认模板、自定义前缀格式，以及关闭「保留已输入的正文」。格式支持 `${type}`、`${emoji}`、`${name}`、`${description}`。

插件不会暂存文件或执行提交。OpenIDEA 读取草稿时会保存纳入提交的文件；弹窗期间草稿发生变化时，插件不会覆盖新内容。光标和选区由 OpenIDEA 管理。

## 开发与发布

需要 [rustup](https://rustup.rs/) 和 OpenIDEA `v0.1.58` 对应的 [`openidea-plugin` 工具](https://openidea.sh/zh/plugins/quickstart)。

```sh
cargo test --locked
openidea-plugin build
openidea-plugin pack
```

推送 `main` 或提交 PR 会运行测试，并在 GitHub Actions 上传校验过的 `.oiplugin` 和 SHA-256。发布时同步更新 `Cargo.toml`、`plugin.toml` 和 `Cargo.lock` 中的项目版本，提交后推送对应的 `vX.Y.Z` 标签。标签校验通过后，Actions 会将同一份安装包和校验文件发布到 GitHub Releases，不需要额外的发布令牌。

## 许可证

[MIT](LICENSE)。
