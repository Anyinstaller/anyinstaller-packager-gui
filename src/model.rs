//! Shared application vocabulary and UI state types.

use std::path::PathBuf;

use crate::i18n;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    App,
    Defaults,
    Inputs,
    Package,
    Settings,
}

impl Step {
    pub const ALL: [Step; 4] = [Step::App, Step::Defaults, Step::Inputs, Step::Package];

    pub fn index(self) -> usize {
        match self {
            Step::App => 0,
            Step::Defaults => 1,
            Step::Inputs => 2,
            Step::Package => 3,
            Step::Settings => 4,
        }
    }

    pub fn number(self) -> &'static str {
        match self {
            Step::App => "01",
            Step::Defaults => "02",
            Step::Inputs => "03",
            Step::Package => "04",
            Step::Settings => "S",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Step::App => "应用信息",
            Step::Defaults => "安装默认值",
            Step::Inputs => "运行组件",
            Step::Package => "签名与打包",
            Step::Settings => "设置",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Step::App => "身份与外观",
            Step::Defaults => "安装行为",
            Step::Inputs => "市场、载荷与资源",
            Step::Package => "证书与输出",
            Step::Settings => "网络与自动检测",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Step::App => "编辑 AIP v1 的应用名称、图标与安装界面背景。",
            Step::Defaults => "设置安装器首次打开时的默认安装行为。",
            Step::Inputs => "从市场下载或导入本机组件，并整理 payload 与客户端资源。",
            Step::Package => "选择签名方式、配置 packager，并输出最终单文件安装器。",
            Step::Settings => "管理 GitHub 加速、出口 IP 自动检测与本机组件定位。",
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Step::App => Some(Step::Defaults),
            Step::Defaults => Some(Step::Inputs),
            Step::Inputs => Some(Step::Package),
            Step::Package => None,
            Step::Settings => None,
        }
    }

    pub fn previous(self) -> Option<Self> {
        match self {
            Step::App => None,
            Step::Defaults => Some(Step::App),
            Step::Inputs => Some(Step::Defaults),
            Step::Package => Some(Step::Inputs),
            Step::Settings => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackgroundMode {
    #[default]
    Default,
    Image,
    Color,
    Material,
}

impl BackgroundMode {
    pub const ALL: [BackgroundMode; 4] = [
        BackgroundMode::Default,
        BackgroundMode::Image,
        BackgroundMode::Color,
        BackgroundMode::Material,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BackgroundMode::Default => "默认白色",
            BackgroundMode::Image => "图片",
            BackgroundMode::Color => "纯色",
            BackgroundMode::Material => "系统材质",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackgroundMaterial {
    #[default]
    Acrylic,
    AcrylicBlur,
    Mica,
    WindowsManaged,
    Transparent,
}

impl BackgroundMaterial {
    pub const ALL: [BackgroundMaterial; 5] = [
        BackgroundMaterial::Acrylic,
        BackgroundMaterial::AcrylicBlur,
        BackgroundMaterial::Mica,
        BackgroundMaterial::WindowsManaged,
        BackgroundMaterial::Transparent,
    ];

    pub fn value(self) -> &'static str {
        match self {
            BackgroundMaterial::Acrylic => "acrylic",
            BackgroundMaterial::AcrylicBlur => "acrylicBlur",
            BackgroundMaterial::Mica => "mica",
            BackgroundMaterial::WindowsManaged => "windowsManaged",
            BackgroundMaterial::Transparent => "transparent",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BackgroundMaterial::Acrylic => "Acrylic",
            BackgroundMaterial::AcrylicBlur => "Acrylic + Blur",
            BackgroundMaterial::Mica => "Mica",
            BackgroundMaterial::WindowsManaged => "Windows Managed",
            BackgroundMaterial::Transparent => "透明",
        }
    }

    pub fn from_value(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|material| material.value().eq_ignore_ascii_case(value))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SignMode {
    #[default]
    Unsigned,
    Thumbprint,
    Pfx,
}

impl SignMode {
    pub const ALL: [SignMode; 3] = [SignMode::Unsigned, SignMode::Thumbprint, SignMode::Pfx];

    pub fn label(self) -> &'static str {
        match self {
            SignMode::Unsigned => "本地未签名",
            SignMode::Thumbprint => "证书存储",
            SignMode::Pfx => "PFX 文件",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            SignMode::Unsigned => "适合本地调试；正式发布不推荐使用。",
            SignMode::Thumbprint => "使用当前用户证书存储中的 SHA-1 指纹。",
            SignMode::Pfx => "从 PFX 文件签名，密码通过环境变量传入。",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum RegionStatus {
    #[default]
    Unknown,
    Checking,
    Domestic {
        ip: String,
        country_code: String,
        country: String,
        fallback: bool,
    },
    Overseas {
        ip: String,
        country_code: String,
        country: String,
    },
}

impl RegionStatus {
    pub fn label(&self) -> String {
        match self {
            RegionStatus::Unknown => i18n::tr("出口 IP 尚未检测"),
            RegionStatus::Checking => i18n::tr("正在检测出口 IP..."),
            RegionStatus::Domestic {
                ip,
                country_code,
                country,
                fallback,
            } => {
                if *fallback {
                    format!("{} ({ip})", i18n::tr("无法访问 ipwho.is，按国内处理"))
                } else {
                    format!(
                        "{} · {country} ({country_code}) · {ip}",
                        i18n::tr("国内出口")
                    )
                }
            }
            RegionStatus::Overseas {
                ip,
                country_code,
                country,
            } => format!(
                "{} · {country} ({country_code}) · {ip}",
                i18n::tr("海外出口")
            ),
        }
    }

    pub fn ip(&self) -> String {
        match self {
            RegionStatus::Domestic { ip, .. } | RegionStatus::Overseas { ip, .. } => ip.clone(),
            RegionStatus::Unknown => i18n::tr("尚未检测"),
            RegionStatus::Checking => i18n::tr("检测中"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiField {
    Name,
    Icon,
    BackgroundImage,
    BackgroundColor,
    InstallLocation,
    BuildDir,
    Stub,
    Client,
    Backend,
    Payload,
    ClientAssets,
    Packager,
    Output,
    Pfx,
    PfxPasswordEnv,
    Thumbprint,
    TimestampUrl,
    Signtool,
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub field: UiField,
    pub step: Step,
    pub message: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BuildPhase {
    #[default]
    Idle,
    Preparing,
    Running,
    Success,
    Failure,
}

impl BuildPhase {
    pub fn is_busy(self) -> bool {
        matches!(self, BuildPhase::Preparing | BuildPhase::Running)
    }

    pub fn label(self) -> &'static str {
        match self {
            BuildPhase::Idle => "等待构建",
            BuildPhase::Preparing => "准备输入",
            BuildPhase::Running => "正在打包",
            BuildPhase::Success => "构建成功",
            BuildPhase::Failure => "构建失败",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeTone {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub text: String,
    pub tone: NoticeTone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathTarget {
    LoadConfig,
    SaveConfigAs,
    BuildDir,
    Stub,
    Client,
    Backend,
    Payload,
    ClientAssets,
    Packager,
    Output,
    Icon,
    Background,
    ImportCustomComponent,
    Pfx,
    Signtool,
}

pub struct DetectedWorkspace {
    pub root: PathBuf,
    pub packager: PathBuf,
    pub stub: PathBuf,
    pub client: PathBuf,
    pub backend: PathBuf,
    pub client_assets: Option<PathBuf>,
    pub build_dir: PathBuf,
}

impl DetectedWorkspace {
    pub fn found_count(&self) -> usize {
        [
            Some(&self.packager),
            Some(&self.stub),
            Some(&self.client),
            Some(&self.backend),
            self.client_assets.as_ref(),
        ]
        .into_iter()
        .flatten()
        .filter(|path| path.exists())
        .count()
    }
}
