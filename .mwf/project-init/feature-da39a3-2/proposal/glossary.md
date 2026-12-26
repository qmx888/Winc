# Glossary

## Winc（Winc）

以 Rust 编写的桌面编辑器，基于自研 UI 工具包 CPUI，支持 macOS、Linux、Windows。
_Avoid_: wink、WinkEditor

## CPUI（CPUI）

Winc 使用的自研 UI 工具包，负责窗口与界面渲染，渲染层为 cpui-render。
_Avoid_: Winc UI、自研 UI 框架

## 外部工具（ExternalTool）

用户定义的可运行外部命令配置，包含命令、参数、工作目录、环境变量与输出方式等字段。
_Avoid_: 外部命令插件、third-party tool

## 审批哈希（Approval Hash）

配置内容的摘要值，用于判断项目配置是否变化，并在内容变化后要求用户重新确认。
_Avoid_: 配置校验码、approval digest

## 运行配置（RunConfig）

保存在项目运行配置文件中、描述一次终端运行命令及启动参数的配置记录。
_Avoid_: 运行项、run preset
