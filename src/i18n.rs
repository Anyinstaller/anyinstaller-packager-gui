//! UI translations for the six supported interface languages.

use std::cell::Cell;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    En,
    #[default]
    ZhCn,
    Hi,
    Es,
    Fr,
    Ar,
}

impl Language {
    pub const ALL: [Language; 6] = [
        Language::En,
        Language::ZhCn,
        Language::Hi,
        Language::Es,
        Language::Fr,
        Language::Ar,
    ];

    pub fn native_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::ZhCn => "简体中文",
            Language::Hi => "हिन्दी",
            Language::Es => "Español",
            Language::Fr => "Français",
            Language::Ar => "العربية",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::ZhCn => "zh-cn",
            Language::Hi => "hi",
            Language::Es => "es",
            Language::Fr => "fr",
            Language::Ar => "ar",
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Language::Ar)
    }
}

thread_local! {
    static CURRENT: Cell<Language> = const { Cell::new(Language::ZhCn) };
}

pub fn set_current(language: Language) {
    CURRENT.with(|current| current.set(language));
}

pub fn current() -> Language {
    CURRENT.with(Cell::get)
}

pub fn tr(source: &str) -> String {
    tr_lang(source, current())
}

pub fn tr_lang(source: &str, language: Language) -> String {
    if language == Language::ZhCn {
        return source.to_string();
    }
    for row in TRANSLATIONS {
        if row.zh == source {
            return match language {
                Language::En => row.en,
                Language::ZhCn => row.zh,
                Language::Hi => row.hi,
                Language::Es => row.es,
                Language::Fr => row.fr,
                Language::Ar => row.ar,
            }
            .to_string();
        }
    }
    if language != Language::ZhCn {
        for (zh, en) in EN_FALLBACK {
            if *zh == source {
                return (*en).to_string();
            }
        }
        for (zh, en) in DYNAMIC_SUFFIXES {
            if let Some(rest) = source.strip_suffix(zh) {
                return format!("{}{en}", tr_lang(rest, language));
            }
        }
        for (zh, en) in DYNAMIC_PREFIXES {
            if let Some(rest) = source.strip_prefix(zh) {
                return format!("{en}{}", tr_lang(rest, language));
            }
        }
        if let Some((left, right)) = source.split_once('：') {
            let translated_left = tr_lang(left, language);
            if !translated_left
                .chars()
                .any(|ch| ('\u{3400}'..='\u{9fff}').contains(&ch))
            {
                return format!("{translated_left}: {right}");
            }
        }
        if let Some(rest) = source
            .strip_prefix("发现 ")
            .and_then(|value| value.strip_suffix(" 个问题，已定位到第一项。"))
        {
            return format!("Found {rest} issues; moved to the first one.");
        }
        if let Some(rest) = source
            .strip_prefix("已自动定位 ")
            .and_then(|value| value.strip_suffix(" 个构建输入。"))
        {
            return format!("Detected {rest} build inputs.");
        }
    }
    if let Some(rest) = source.strip_prefix("已定位工作区：") {
        return format!("{}{}", tr_lang("已定位工作区：", language), rest);
    }
    source.to_string()
}

struct Translation {
    zh: &'static str,
    en: &'static str,
    hi: &'static str,
    es: &'static str,
    fr: &'static str,
    ar: &'static str,
}

macro_rules! translations {
    ($(($zh:expr, $en:expr, $hi:expr, $es:expr, $fr:expr, $ar:expr)),+ $(,)?) => {
        &[$(Translation { zh: $zh, en: $en, hi: $hi, es: $es, fr: $fr, ar: $ar }),+]
    };
}

static DYNAMIC_PREFIXES: &[(&str, &str)] = &[
    ("配置已保存：", "Configuration saved: "),
    ("配置已导出：", "Configuration exported: "),
    ("已载入 AIP 配置：", "AIP configuration loaded: "),
    ("已导入自定义组件：", "Imported custom components: "),
    ("已应用市场组件：", "Applied marketplace component: "),
    ("安装器已生成：", "Installer created: "),
    (
        "GitHub 加速设置已保存：",
        "GitHub acceleration settings saved: ",
    ),
    ("开始下载 ", "Starting download: "),
    (
        "市场组件下载失败：",
        "Marketplace component download failed: ",
    ),
    ("保存配置失败：", "Failed to save configuration: "),
    ("构建准备失败：", "Build preparation failed: "),
    ("环境变量 ", "Environment variable "),
    ("图标文件无效：", "Invalid icon file: "),
    ("背景图片无效：", "Invalid background image: "),
    ("请选择", "Select "),
    ("应用名称不能超过 ", "App name must not exceed "),
    (
        "环境变量引用未闭合：",
        "Unterminated environment variable reference: ",
    ),
    (
        "环境变量引用为空：",
        "Empty environment variable reference: ",
    ),
    (
        "默认安装位置必须是本地绝对盘符路径：",
        "Install location must be an absolute local drive path: ",
    ),
    (
        "路径组件不能以点或空格结尾：",
        "Path component must not end with a dot or space: ",
    ),
    (
        "路径包含 Windows 保留设备名：",
        "Path contains a reserved Windows device name: ",
    ),
    (
        "默认安装位置不能是盘符根目录：",
        "Install location must not be a drive root: ",
    ),
    ("默认安装位置不能是", "Install location must not be "),
    (
        "市场目录已从 jsDelivr 加载，共 ",
        "Market catalog loaded from jsDelivr: ",
    ),
    ("市场目录加载失败：", "Market catalog load failed: "),
    ("packager 已是最新版本：", "Packager is up to date: "),
    ("packager 已更新到 ", "Packager updated to "),
    ("packager 已更新：", "Packager updated: "),
    ("packager 更新失败：", "Packager update failed: "),
    ("检测到国内出口 ", "Detected domestic exit "),
    ("检测到海外出口 ", "Detected overseas exit "),
    (
        "保存加速设置失败：",
        "Failed to save acceleration settings: ",
    ),
    ("已定位工作区：", "Workspace located: "),
    ("已自动定位 ", "Detected "),
    ("输入校验失败：", "Input validation failed: "),
    ("打包完成：", "Build completed: "),
    ("packager 退出码：", "Packager exit code: "),
    ("构建路径不是目录：", "Build path is not a directory: "),
    (
        "输出文件必须位于构建目录之外：",
        "Output file must be outside the build directory: ",
    ),
    ("无法启动 packager：", "Failed to start packager: "),
    ("等待 packager 失败：", "Failed waiting for packager: "),
    (
        "读取 packager 输出失败：",
        "Failed to read packager output: ",
    ),
    (
        "客户端资源目录不存在：",
        "Client assets directory does not exist: ",
    ),
    (
        "客户端资源目录不能是重解析点：",
        "Client assets directory must not be a reparse point: ",
    ),
    (
        "客户端资源路径不是目录：",
        "Client assets path is not a directory: ",
    ),
    (
        "客户端资源中不能包含重解析点：",
        "Client assets must not contain reparse points: ",
    ),
    (
        "客户端资源只能包含普通文件：",
        "Client assets may contain only regular files: ",
    ),
    ("资源路径越界：", "Asset path escapes its root: "),
    ("无法同步客户端资源：", "Failed to sync client assets: "),
    ("无法同步 ", "Failed to sync "),
    ("无法读取资源目录：", "Failed to read assets directory: "),
    ("无法读取资源元数据：", "Failed to read asset metadata: "),
    ("无法创建资源目录：", "Failed to create assets directory: "),
    ("无法创建输出目录：", "Failed to create output directory: "),
    ("无法创建构建目录：", "Failed to create build directory: "),
    (
        "无法创建更新临时文件：",
        "Failed to create update temporary file: ",
    ),
    (
        "无法创建解压目录：",
        "Failed to create extraction directory: ",
    ),
    ("无法创建目录：", "Failed to create directory: "),
    ("无法写入 ", "Failed to write "),
    ("无法解析路径：", "Failed to resolve path: "),
    ("无法解析 ", "Failed to resolve "),
    (
        "无法读取 packager 更新清单：",
        "Failed to read packager update manifest: ",
    ),
    (
        "无法读取最新 Release 元数据：",
        "Failed to read latest Release metadata: ",
    ),
    (
        "无法读取 packager 下载流",
        "Failed to read packager download stream",
    ),
    (
        "无法创建 packager 目录：",
        "Failed to create packager directory: ",
    ),
    (
        "无法创建更新缓存目录：",
        "Failed to create update cache directory: ",
    ),
    (
        "更新清单中的 packager 资产名不匹配：",
        "Update manifest packager asset name mismatch: ",
    ),
    ("下载 packager 失败：", "Failed to download packager: "),
    ("无法准备新 packager：", "Failed to prepare new packager: "),
    (
        "无法替换 packager，文件可能正在使用：",
        "Failed to replace packager; the file may be in use: ",
    ),
    ("packager ZIP 路径不安全：", "Unsafe path in packager ZIP: "),
    (
        "packager ZIP 路径包含非普通组件：",
        "Packager ZIP path contains a non-normal component: ",
    ),
    ("packager.exe 不存在：", "packager.exe does not exist: "),
    ("无法运行 packager.exe：", "Failed to run packager.exe: "),
    (
        "无法解析 packager 路径：",
        "Failed to resolve packager path: ",
    ),
    ("Release 中缺少资产：", "Release is missing asset: "),
    (
        "Release 资产缺少 GitHub SHA-256 digest：",
        "Release asset is missing GitHub SHA-256 digest: ",
    ),
    (
        "Release 资产 digest 不是 SHA-256：",
        "Release asset digest is not SHA-256: ",
    ),
    (
        "Release 资产 SHA-256 digest 格式无效：",
        "Release asset SHA-256 digest is invalid: ",
    ),
    ("ipwho.is 检测失败：", "ipwho.is detection failed: "),
    ("ipwho.is 请求失败：", "ipwho.is request failed: "),
    (
        "无法创建市场缓存目录：",
        "Failed to create marketplace cache directory: ",
    ),
    (
        "压缩包中缺少可执行文件：",
        "Archive is missing executable: ",
    ),
    (
        "压缩包中缺少资源目录：",
        "Archive is missing assets directory: ",
    ),
    (
        "组件缓存被其他进程同时创建：",
        "Component cache was created concurrently: ",
    ),
    ("无法提交组件缓存：", "Failed to commit component cache: "),
    (
        "校验文件中的 SHA-256 无效：",
        "Invalid SHA-256 in checksum file: ",
    ),
    ("校验文件中没有找到 ", "Checksum file does not contain "),
    ("下载失败：", "Download failed: "),
    (
        "无法创建下载临时文件：",
        "Failed to create download temporary file: ",
    ),
    (
        "SHA-256 校验失败：期望 ",
        "SHA-256 verification failed: expected ",
    ),
    ("无法创建文件：", "Failed to create file: "),
    ("解压文件失败：", "Failed to extract file: "),
    ("ZIP 条目路径不安全：", "Unsafe ZIP entry path: "),
    (
        "ZIP 条目路径包含非普通组件：",
        "ZIP entry path contains a non-normal component: ",
    ),
    (
        "不支持的市场目录 schema：",
        "Unsupported marketplace catalog schema: ",
    ),
    (
        "市场目录包含重复组件 id：",
        "Marketplace catalog contains duplicate component id: ",
    ),
    (
        "GitHub 仓库名称必须使用 owner/repo 格式：",
        "GitHub repository must use owner/repo format: ",
    ),
    (
        "无法创建设置目录：",
        "Failed to create settings directory: ",
    ),
    ("无法写入 GUI 设置：", "Failed to write GUI settings: "),
];

static DYNAMIC_SUFFIXES: &[(&str, &str)] = &[
    (
        "，已自动启用 GitHub 加速。",
        ", GitHub acceleration enabled automatically.",
    ),
    (
        "，已自动关闭 GitHub 加速。",
        ", GitHub acceleration disabled automatically.",
    ),
    (" 个组件。", " components."),
    (" 个构建输入。", " build inputs."),
    (
        " 个问题，已定位到第一项。",
        " issues; moved to the first one.",
    ),
    (" 个字符", " characters"),
    (" 尚未设置", " is not set"),
    (" 不存在或不是文件", " does not exist or is not a file"),
    (" 不存在：", " does not exist: "),
    (" 不能是重解析点：", " must not be a reparse point: "),
    (" 不是普通文件：", " is not a regular file: "),
    ("，实际 ", ", actual "),
    (" 缺少 name", " is missing name"),
    (" 的 sha256 无效", " has an invalid sha256"),
    (" 的 license 无效", " has an invalid license"),
    (" 未定义", " is not defined"),
];

static EN_FALLBACK: &[(&str, &str)] = &[
    ("载入 AIP 配置", "Load AIP configuration"),
    ("导出 AIP 配置", "Export AIP configuration"),
    ("选择构建目录", "Choose build directory"),
    ("选择 stub.exe", "Choose stub.exe"),
    ("选择 client.exe", "Choose client.exe"),
    ("选择 backend.exe", "Choose backend.exe"),
    ("选择 payload.zip", "Choose payload.zip"),
    ("选择客户端 assets 目录", "Choose client assets directory"),
    ("选择 packager.exe", "Choose packager.exe"),
    ("选择安装器输出位置", "Choose installer output"),
    ("选择应用图标", "Choose app icon"),
    ("选择背景图片", "Choose background image"),
    ("选择 PFX 签名证书", "Choose PFX signing certificate"),
    ("选择 signtool.exe", "Choose signtool.exe"),
    ("导入自定义运行组件目录", "Import custom runtime component directory"),
    ("自动定位", "Auto discovery"),
    ("config.toml 与固定命名的输入文件会写入这里；输出必须在目录外。", "config.toml and fixed-name inputs are written here; the output must be outside this directory."),
    ("目录不存在时会自动创建", "Created automatically if missing"),
    ("界面会把 stub、client、backend 同步为构建目录中的固定文件名。", "The GUI copies stub, client, and backend into fixed build-directory names."),
    ("必须是不带现有 Authenticode 证书表的未签名 stub", "Must be an unsigned stub without an existing Authenticode certificate table"),
    ("AIP 安装界面进程", "AIP installer UI process"),
    ("AIP 安装执行器", "AIP installation executor"),
    ("payload.zip 是安装载荷；客户端 assets 会递归合并到 build/assets。", "payload.zip is the installation payload; client assets are merged into build/assets."),
    ("ZIP 至少包含一个文件，只允许 store/deflate", "ZIP must contain at least one file and use only store/deflate"),
    ("客户端资源目录（assets，可选）", "Client assets directory (optional)"),
    ("仅当客户端需要外部运行时资源时填写；Rune 等单文件客户端留空", "Only for clients with external runtime assets; leave empty for single-file clients such as Rune"),
    ("同步是合并写入，不会在打包前删除构建目录中已有的资源文件。", "Synchronization is additive and does not delete existing build assets."),
    ("尚未载入组件目录。", "The component index has not been loaded."),
    ("正在通过 jsDelivr 获取组件目录...", "Loading the component index through jsDelivr..."),
    ("选择签名方式、配置 packager，并输出最终单文件安装器。", "Choose a signing method, configure packager, and produce the final single-file installer."),
    ("打包器负责最终 AIP 校验、签名和自解包验证。", "The packager performs final AIP validation, signing, and self-extraction verification."),
    ("默认查找同工作区的 target/release 或与 GUI 同目录", "Searches target/release in the workspace or next to the GUI"),
    ("必须是构建目录之外的 .exe 路径；父目录会自动创建", "Must be an .exe path outside the build directory; parent folders are created automatically"),
    ("同名文件存在时允许打包器原子替换。", "Allow the packager to atomically replace an existing file."),
    ("正式发布建议配置代码签名和 RFC 3161 时间戳。", "Code signing and an RFC 3161 timestamp are recommended for public releases."),
    ("证书存储", "Certificate store"),
    ("使用当前用户证书存储中的 SHA-1 指纹。", "Use a SHA-1 thumbprint from the current user certificate store."),
    ("PFX 文件", "PFX file"),
    ("从 PFX 文件签名，密码通过环境变量传入。", "Sign with a PFX file and pass its password through an environment variable."),
    ("适合本地调试；正式发布不推荐使用。", "Suitable for local debugging; not recommended for public releases."),
    ("未配置签名：正式发布不推荐使用。", "Signing is not configured; public release is not recommended."),
    ("当前用户证书存储中的 40 位十六进制指纹", "40 hexadecimal characters from the current user certificate store"),
    ("证书文件不能位于构建目录或安装目录内", "The certificate must not be inside the build or install directory"),
    ("只传环境变量名，GUI 与命令行日志不会显示密码值", "Only the environment variable name is passed; the password is never logged"),
    ("未填写 signtool 时，会从 PATH 与 Windows SDK 查找。", "If signtool is omitted, it is found through PATH or the Windows SDK."),
    ("未配置签名时不会使用此值", "Unused when signing is not configured"),
    ("留空则自动查找", "Leave empty to auto-detect"),
    ("留空时使用应用名称", "Uses the app name when empty"),
    ("输出安装器", "Output installer"),
    ("签名描述（可选）", "Signature description (optional)"),
    ("这些值会写入 config.toml 并用于窗口标题与快捷方式。", "These values are written to config.toml and used for the window title and shortcuts."),
    ("1–128 个字符，不能包含控制字符", "1–128 characters; control characters are not allowed"),
    ("推荐 .ico；也可由打包器转换 PNG、WebP、AVIF", "ICO recommended; the packager can convert PNG, WebP, or AVIF"),
    ("支持图片、特殊材质或纯色。背景只影响安装界面。", "Supports images, system materials, or solid colors. Background only affects the installer UI."),
    ("绝对路径，或相对于 config.toml 的路径", "Absolute path or a path relative to config.toml"),
    ("必须是 6 位 #RRGGBB；不接受 #RGB 或带 alpha 的颜色", "Must be a 6-digit #RRGGBB color; #RGB and alpha colors are not accepted"),
    ("未设置 background 键。安装器使用 AIP 规定的白色回退背景。", "background is not set; the AIP white fallback is used."),
    ("材质不受支持时，客户端按协议回退到白色背景，不中断安装。", "Unsupported materials fall back to white without interrupting installation."),
    ("推荐值不会随名称自动变化，避免覆盖手工修改。", "The recommended value does not follow name changes, preserving manual edits."),
    ("安装到当前用户的 FOLDERID_Programs。", "Installed under the current user's FOLDERID_Programs."),
    ("安装到当前用户的 FOLDERID_Desktop。", "Created under the current user's FOLDERID_Desktop."),
    ("两个选项都是安装器的初始值，用户可在安装时修改。", "Both options are initial installer values and can be changed during installation."),
    ("默认值不是任意脚本入口，安装行为仍由 backend 固定执行。", "Defaults are not arbitrary script entry points; backend still controls installation behavior."),
    ("安装位置会由 backend 展开环境变量、检查受保护目录与 reparse point。", "backend expands environment variables and checks protected directories and reparse points."),
    ("payload 中的程序、脚本与 DLL 不会被安装器执行。", "Executables, scripts, and DLLs in the payload are never executed by the installer."),
    ("客户端", "Client"),
    ("后端", "Backend"),
    ("官方", "Official"),
    ("社区", "Community"),
    ("构建任务已启动。", "Build task started."),
    ("发现 {} 个问题，已定位到第一项。", "Found {} issues; moved to the first one."),
    ("安装器已生成：{}", "Installer created: {}"),
    ("已载入 AIP 配置：{}", "AIP configuration loaded: {}"),
    ("配置已保存：{}", "Configuration saved: {}"),
    ("配置已导出：{}", "Configuration exported: {}"),
    ("已导入自定义组件：{}", "Imported custom components: {}"),
    ("已应用市场组件：{} {}", "Applied marketplace component: {} {}"),
    ("正在准备构建目录...", "Preparing the build directory..."),
    ("更新 packager", "Update packager"),
    ("从官方 GitHub Release 下载最新 packager.exe，校验 SHA-256 后原子替换当前文件。", "Download the latest packager.exe from the official GitHub Release, verify SHA-256, and atomically replace the current file."),
    ("当前 packager", "Current packager"),
    ("未选择 packager.exe", "No packager.exe selected"),
    ("检查并更新 packager", "Check and update packager"),
    ("使用当前 GitHub 加速设置；构建期间不能更新。", "Uses the current GitHub acceleration settings; unavailable while building."),
    ("更新只替换 packager.exe，不会修改 AIP 配置、构建目录或输入文件。", "The update replaces only packager.exe; AIP configuration, build directories, and input files are unchanged."),
    ("正在检查 packager 更新...", "Checking packager updates..."),
    ("正在解析最新 Release 版本...", "Resolving the latest release version..."),
    ("正在读取最新 Release 的 SHA-256...", "Reading SHA-256 from the latest release..."),
    ("正在通过 GitHub 加速下载 packager...", "Downloading packager through GitHub acceleration..."),
    ("正在从 GitHub 直接下载 packager...", "Downloading packager directly from GitHub..."),
    ("正在校验并解压 packager...", "Verifying and extracting packager..."),
    ("正在安装 packager...", "Installing packager..."),
    ("packager 更新线程意外退出。", "The packager update thread exited unexpectedly."),
    ("尚未自动定位工作区", "Workspace has not been detected automatically"),
    ("构建线程意外结束，请查看日志。", "The build thread exited unexpectedly; check the log."),
    ("无法访问 ipwho.is，已按国内出口处理并自动启用加速。", "ipwho.is is unavailable; domestic routing is assumed and acceleration was enabled automatically."),
    ("打包失败，请根据日志修正输入或签名配置。", "Build failed. Fix the inputs or signing settings based on the log."),
    ("正在构建，不能同时更新 packager。", "A build is running; packager cannot be updated at the same time."),
    ("packager 正在更新，请稍候。", "packager is updating; please wait."),
    ("请先选择 packager.exe 的保存路径。", "Choose the save path for packager.exe first."),
    ("Rune 运行时尚未连接。", "The Rune runtime is not connected yet."),
    ("正在检查 packager 最新版本...", "Checking for the latest packager version..."),
    ("Rune 运行时尚未就绪", "The Rune runtime is not ready"),
    ("不可用", "Unavailable"),
    ("Rune 运行时尚未就绪，默认国内", "The Rune runtime is not ready; defaulting to domestic"),
    ("已有组件正在下载，请稍候。", "A component is already downloading; please wait."),
    ("准备下载...", "Preparing download..."),
    ("没有可用的市场缓存", "No usable marketplace cache was found"),
    ("已启动工作区、出口 IP 与市场目录自动检测。", "Automatic workspace, exit IP, and marketplace detection started."),
    ("未找到 Anyinstaller 工作区，请手动选择输入文件。", "No Anyinstaller workspace was found; choose input files manually."),
    ("配置通过 AIP v1 基础校验。", "Configuration passed basic AIP v1 validation."),
    ("当前已有打包任务在运行。", "A build task is already running."),
    ("请选择包含运行组件的文件夹", "Choose a folder containing runtime components"),
    ("目录中没有 client.exe、backend.exe 或 stub.exe", "The folder contains no client.exe, backend.exe, or stub.exe"),
    ("正在整理构建目录并同步输入文件...", "Preparing the build directory and syncing inputs..."),
    ("构建目录已就绪，开始调用 packager.exe。", "The build directory is ready; starting packager.exe."),
    ("PFX 证书不能放在构建目录内", "The PFX certificate cannot be inside the build directory"),
    ("PFX 模式需要填写密码环境变量名", "PFX mode requires the password environment variable name"),
    ("输出路径缺少父目录", "The output path has no parent directory"),
    ("输出文件已存在；启用“覆盖已有输出”后才能替换", "The output file already exists; enable overwrite before replacing it"),
    ("无法写入构建目录中的 config.toml", "Failed to write config.toml in the build directory"),
    ("packager.toml schema 必须为 1", "packager.toml schema must be 1"),
    ("packager.toml 的 SHA-256 格式无效", "packager.toml contains an invalid SHA-256"),
    ("无法从 jsDelivr 获取市场目录", "Failed to fetch the marketplace catalog from jsDelivr"),
    ("读取市场目录失败", "Failed to read the marketplace catalog"),
    ("catalog.toml 格式无效", "catalog.toml has an invalid format"),
    ("出口 IP 检测请求失败", "Exit IP detection request failed"),
    ("读取 ipwho.is 响应失败", "Failed to read the ipwho.is response"),
    ("ipwho.is 响应格式无效", "The ipwho.is response has an invalid format"),
    ("ipwho.is 响应缺少 country_code", "The ipwho.is response is missing country_code"),
    ("未知", "Unknown"),
    ("GitHub 加速地址必须以 http:// 或 https:// 开头", "GitHub acceleration URL must start with http:// or https://"),
    ("GitHub 加速地址不能包含空白或控制字符", "GitHub acceleration URL must not contain whitespace or control characters"),
    ("读取 packager 更新清单失败", "Failed to read the packager update manifest"),
    ("packager 更新清单格式无效", "The packager update manifest has an invalid format"),
    ("读取 GitHub Release API 响应失败", "Failed to read the GitHub Release API response"),
    ("GitHub Release API 响应无效", "The GitHub Release API response is invalid"),
    ("已存在与最新 Release 匹配的缓存，直接复用。", "A cache matching the latest Release already exists; reusing it."),
    ("正在通过 GitHub 加速下载...", "Downloading through GitHub acceleration..."),
    ("正在从 GitHub 直连下载...", "Downloading directly from GitHub..."),
    ("加速下载的 SHA-256 不匹配，回退到 GitHub 直连。", "Accelerated download SHA-256 mismatch; falling back to GitHub direct."),
    ("加速下载失败，回退到 GitHub 直连。", "Accelerated download failed; falling back to GitHub direct."),
    ("组件缓存路径无效", "Component cache path is invalid"),
    ("组件已下载但没有找到可执行文件", "Component downloaded but no executable was found"),
    ("下载文件超过 512 MiB 限制", "Downloaded file exceeds the 512 MiB limit"),
    ("读取下载内容失败", "Failed to read downloaded content"),
    ("写入下载文件失败", "Failed to write the downloaded file"),
    ("刷新下载文件失败", "Failed to flush the downloaded file"),
    ("无法打开下载文件进行哈希校验", "Failed to open the downloaded file for hash verification"),
    ("读取下载文件失败", "Failed to read the downloaded file"),
    ("无法打开组件 ZIP", "Failed to open the component ZIP"),
    ("组件 ZIP 格式无效", "Component ZIP has an invalid format"),
    ("组件 ZIP 条目过多", "Component ZIP has too many entries"),
    ("读取 ZIP 条目失败", "Failed to read ZIP entry"),
    ("组件 ZIP 不能包含加密条目", "Component ZIP must not contain encrypted entries"),
    ("组件 ZIP 不能包含符号链接", "Component ZIP must not contain symbolic links"),
    ("组件 ZIP 单文件超过 512 MiB", "A component ZIP file exceeds 512 MiB"),
    ("组件 ZIP 解压后超过 1 GiB", "Component ZIP expands beyond 1 GiB"),
    ("市场目录没有组件", "The marketplace catalog has no components"),
    ("无法序列化 GUI 设置", "Failed to serialize GUI settings"),
    ("正在自动检测", "Detecting automatically"),
    ("透明", "Transparent"),
    ("最新 Release", "Latest Release"),
    ("例如 path\\to\\client\\assets", "For example path\\to\\client\\assets"),
    ("packager 自更新只支持 Windows", "packager self-update is supported only on Windows"),
    ("请选择文件名严格为 packager.exe 的路径", "Choose a path whose file name is exactly packager.exe"),
    ("packager 路径缺少父目录", "The packager path has no parent directory"),
    ("正在读取 jsDelivr 更新清单和 SHA-256...", "Reading the jsDelivr update manifest and SHA-256..."),
    ("正在通过 GitHub 加速下载 packager...", "Downloading packager through GitHub acceleration..."),
    ("正在从 GitHub 直接下载 packager...", "Downloading packager directly from GitHub..."),
    ("正在校验并解压 packager...", "Verifying and extracting packager..."),
    ("正在安装 packager...", "Installing packager..."),
    ("下载的 packager.exe 无法运行或没有有效版本号", "The downloaded packager.exe cannot run or has no valid version"),
    ("新 packager.exe 安装后无法验证版本", "The new packager.exe could not be verified after installation"),
    ("packager ZIP 超过 64 MiB", "packager ZIP exceeds 64 MiB"),
    ("读取 packager 下载流失败", "Failed to read the packager download stream"),
    ("写入 packager 临时文件失败", "Failed to write the packager temporary file"),
    ("刷新 packager 临时文件失败", "Failed to flush the packager temporary file"),
    ("无法打开 packager ZIP", "Failed to open packager ZIP"),
    ("packager ZIP 格式无效", "packager ZIP has an invalid format"),
    ("读取 packager ZIP 条目失败", "Failed to read packager ZIP entry"),
    ("packager ZIP 不能包含加密条目", "packager ZIP must not contain encrypted entries"),
    ("packager ZIP 不能包含符号链接", "packager ZIP must not contain symbolic links"),
    ("packager ZIP 只能包含根目录的 packager.exe", "packager ZIP may contain only root packager.exe"),
    ("packager ZIP 包含重复的 packager.exe", "packager ZIP contains duplicate packager.exe"),
    ("packager.exe 超过 128 MiB", "packager.exe exceeds 128 MiB"),
    ("解压 packager.exe 失败", "Failed to extract packager.exe"),
    ("packager.exe 解压后大小与 ZIP 声明不一致", "Extracted packager.exe size does not match the ZIP declaration"),
    ("packager ZIP 缺少 packager.exe", "packager ZIP is missing packager.exe"),
    ("无法安装新 packager.exe", "Failed to install the new packager.exe"),
    ("新 packager.exe 验证失败，已恢复旧版本", "New packager.exe verification failed; the previous version was restored"),
    ("packager.exe --version 返回失败状态", "packager.exe --version returned a failure status"),
    ("packager.exe 没有输出版本号", "packager.exe did not output a version"),
    ("应用名称不能为空", "App name cannot be empty"),
    ("应用名称不能包含控制字符", "App name cannot contain control characters"),
    ("默认安装位置不能为空", "Default install location cannot be empty"),
    ("默认安装位置过长", "Default install location is too long"),
    ("图片路径包含控制字符", "Image path contains control characters"),
    ("图片路径必须是本机文件，不能是 URL", "Image path must be a local file, not a URL"),
    ("图片路径不能是 UNC 或设备路径", "Image path cannot be a UNC or device path"),
    ("默认安装位置包含控制字符", "Default install location contains control characters"),
    ("默认安装位置不能包含备用数据流", "Default install location cannot contain an alternate data stream"),
    ("默认安装位置不能包含 . 或 ..", "Default install location cannot contain . or .."),
    ("Windows 目录", "Windows directory"),
    ("Program Files 根目录", "Program Files root"),
    ("Program Files (x86) 根目录", "Program Files (x86) root"),
    ("ProgramData 根目录", "ProgramData root"),
    ("桌面", "Desktop"),
    ("用户主目录", "User profile"),
    ("开始菜单根目录", "Start Menu root"),
];

static TRANSLATIONS: &[Translation] = translations![
    ("AIP 配置", "AIP configuration", "AIP कॉन्फ़िग", "Configuración AIP", "Configuration AIP", "إعدادات AIP"),
    ("Windows 可执行文件", "Windows executable", "Windows निष्पादन योग्य", "Ejecutable de Windows", "Exécutable Windows", "ملف Windows قابل للتنفيذ"),
    ("ZIP 载荷", "ZIP payload", "ZIP पेलोड", "Carga ZIP", "Charge ZIP", "حمولة ZIP"),
    ("图标", "Icon", "आइकन", "Icono", "Icône", "أيقونة"),
    ("证书存储", "Certificate store", "प्रमाणपत्र स्टोर", "Almacén de certificados", "Magasin de certificats", "مخزن الشهادات"),
    ("PFX 文件", "PFX file", "PFX फ़ाइल", "Archivo PFX", "Fichier PFX", "ملف PFX"),
    ("客户端", "Client", "क्लाइंट", "Cliente", "Client", "العميل"),
    ("后端", "Backend", "बैकएंड", "Backend", "Backend", "الخادم"),
    ("官方", "Official", "आधिकारिक", "Oficial", "Officiel", "رسمي"),
    ("社区", "Community", "समुदाय", "Comunidad", "Communauté", "مجتمع"),
    ("背景图片", "Background image", "पृष्ठभूमि छवि", "Imagen de fondo", "Image de fond", "صورة الخلفية"),
    ("必须是本地绝对盘符路径；支持 %VAR% 环境变量", "Must be an absolute local drive path; %VAR% environment variables are supported", "स्थानीय ड्राइव का पूर्ण पथ होना चाहिए; %VAR% समर्थित है", "Debe ser una ruta absoluta local; se admiten variables %VAR%", "Chemin absolu local requis ; variables %VAR% prises en charge", "يجب أن يكون مسار قرص محليًا مطلقًا؛ متغيرات %VAR% مدعومة"),
    ("从 jsDelivr 读取目录，从 GitHub Release 下载，并校验 SHA-256。", "Loads the index from jsDelivr, downloads from GitHub Releases, and verifies SHA-256.", "jsDelivr से सूचकांक, GitHub Releases से डाउनलोड और SHA-256 सत्यापन।", "Carga el índice desde jsDelivr, descarga desde GitHub Releases y verifica SHA-256.", "Charge l’index depuis jsDelivr, télécharge depuis GitHub Releases et vérifie SHA-256.", "يحمّل الفهرس من jsDelivr والتنزيلات من GitHub Releases ويتحقق من SHA-256."),
    ("例如：Example App", "Example: Example App", "उदाहरण: Example App", "Ejemplo: Example App", "Exemple : Example App", "مثال: Example App"),
    ("密码环境变量", "Password environment variable", "पासवर्ड एनवायरनमेंट वेरिएबल", "Variable de contraseña", "Variable du mot de passe", "متغير بيئة كلمة المرور"),
    ("默认安装位置", "Default install location", "डिफ़ॉल्ट इंस्टॉल स्थान", "Ubicación predeterminada", "Emplacement par défaut", "موقع التثبيت الافتراضي"),
    ("尚未设置输出", "Output not set", "आउटपुट सेट नहीं है", "Salida sin definir", "Sortie non définie", "المخرج غير محدد"),
    ("十六进制颜色", "Hex color", "हेक्स रंग", "Color hexadecimal", "Couleur hexadécimale", "لون سداسي عشري"),
    ("使用推荐路径", "Use recommended path", "अनुशंसित पथ उपयोग करें", "Usar ruta recomendada", "Utiliser le chemin recommandé", "استخدام المسار الموصى به"),
    ("市场目录加载失败", "Market index failed to load", "मार्केट सूचकांक लोड नहीं हुआ", "No se pudo cargar el índice", "Échec du chargement de l’index", "فشل تحميل فهرس السوق"),
    ("市场目录尚未加载", "Market index not loaded", "मार्केट सूचकांक लोड नहीं है", "Índice sin cargar", "Index non chargé", "فهرس السوق غير محمّل"),
    ("市场目录已加载", "Market index loaded", "मार्केट सूचकांक लोड हुआ", "Índice cargado", "Index chargé", "تم تحميل فهرس السوق"),
    ("市场目录正在加载", "Loading market index", "मार्केट सूचकांक लोड हो रहा है", "Cargando índice", "Chargement de l’index", "جارٍ تحميل فهرس السوق"),
    ("证书 SHA-1 指纹", "Certificate SHA-1 thumbprint", "प्रमाणपत्र SHA-1 थंबप्रिंट", "Huella SHA-1 del certificado", "Empreinte SHA-1 du certificat", "بصمة SHA-1 للشهادة"),
    ("组件作者可以通过 PR 提交 Release 条目。", "Component authors can submit Release entries by pull request.", "घटक लेखक PR से Release प्रविष्टि भेज सकते हैं।", "Los autores pueden enviar entradas de Release mediante PR.", "Les auteurs peuvent proposer une entrée Release via PR.", "يمكن للمؤلفين إرسال إدخالات Release عبر PR."),
    ("client 用它初始化输入框，backend 用它初始化会话状态。", "client uses it to initialize the input; backend uses it for session state.", "client इनपुट के लिए और backend सत्र स्थिति के लिए इसका उपयोग करते हैं।", "client inicializa el campo y backend el estado de sesión.", "client initialise le champ et backend l’état de session.", "يستخدم client هذا لتهيئة الحقل ويستخدمه backend لحالة الجلسة."),
    ("PFX 证书", "PFX certificate", "PFX प्रमाणपत्र", "Certificado PFX", "Certificat PFX", "شهادة PFX"),
    ("RFC 3161 时间戳 URL", "RFC 3161 timestamp URL", "RFC 3161 टाइमस्टैम्प URL", "URL de sello de tiempo RFC 3161", "URL d’horodatage RFC 3161", "عنوان طابع وقت RFC 3161"),
    ("signtool.exe（可选）", "signtool.exe (optional)", "signtool.exe (वैकल्पिक)", "signtool.exe (opcional)", "signtool.exe (facultatif)", "signtool.exe (اختياري)"),
    ("Windows 材质", "Windows material", "Windows सामग्री", "Material de Windows", "Matériau Windows", "مادة Windows"),
    ("界面语言已切换。", "Interface language changed.", "इंटरफ़ेस भाषा बदल गई।", "Idioma de la interfaz cambiado.", "Langue de l’interface modifiée.", "تم تغيير لغة الواجهة."),
    ("Anyinstaller 客户端与后端市场", "Anyinstaller Client & Backend Marketplace", "Anyinstaller क्लाइंट और बैकएंड मार्केट", "Mercado de clientes y backends de Anyinstaller", "Marché clients et backends Anyinstaller", "سوق عملاء وخوادم Anyinstaller"),
    ("通过 GitHub Release 分发的 AIP v1 客户端、后端与 stub。", "AIP v1 clients, backends, and stubs distributed through GitHub Releases.", "GitHub Releases के माध्यम से वितरित AIP v1 क्लाइंट, बैकएंड और stub।", "Clientes, backends y stubs AIP v1 distribuidos por GitHub Releases.", "Clients, backends et stubs AIP v1 distribués via GitHub Releases.", "عملاء وخوادم وstub بنظام AIP v1 تُوزّع عبر GitHub Releases."),
    ("官方 AIP v1 安装界面，使用 PySide6、Qt Quick 与 RinUI。", "Official AIP v1 installer UI built with PySide6, Qt Quick, and RinUI.", "PySide6, Qt Quick और RinUI से बना आधिकारिक AIP v1 इंस्टॉलर UI।", "Interfaz oficial AIP v1 con PySide6, Qt Quick y RinUI.", "Interface AIP v1 officielle avec PySide6, Qt Quick et RinUI.", "واجهة تثبيت AIP v1 رسمية باستخدام PySide6 وQt Quick وRinUI."),
    ("官方 AIP v1 安装执行器，负责安全解压、事务提交与快捷方式创建。", "Official AIP v1 installer executor for safe extraction, transactional commits, and shortcut creation.", "आधिकारिक AIP v1 इंस्टॉलर एक्ज़ीक्यूटर: सुरक्षित निष्कर्षण, लेन-देन और शॉर्टकट।", "Ejecutor oficial AIP v1 para extracción segura, confirmación transaccional y accesos directos.", "Exécuteur AIP v1 officiel pour extraction sécurisée, validation transactionnelle et raccourcis.", "منفّذ تثبيت AIP v1 رسمي للاستخراج الآمن والمعاملات والاختصارات."),
    ("Anyinstaller 官方单文件入口 stub。发布构建必须另行使用 Authenticode 签名流程。", "Official Anyinstaller single-file stub. Release builds still require Authenticode signing.", "आधिकारिक Anyinstaller एकल-फ़ाइल stub। रिलीज़ बिल्ड के लिए Authenticode हस्ताक्षर आवश्यक हैं।", "Stub oficial de archivo único de Anyinstaller. Las versiones públicas requieren firma Authenticode.", "Stub officiel Anyinstaller. Les versions publiques nécessitent une signature Authenticode.", "stub رسمي أحادي الملف من Anyinstaller. تتطلب إصدارات النشر توقيع Authenticode."),
    ("源码", "source", "स्रोत", "fuente", "source", "المصدر"),
    ("偏好设置", "Preferences", "प्राथमिकताएँ", "Preferencias", "Préférences", "التفضيلات"),
    ("AIP // 打包工作台", "AIP // Packager", "AIP // पैकेजर", "AIP // Empaquetador", "AIP // Empaqueteur", "AIP // الحازم"),
    ("自动检测当前出口 IP；国内开启 GitHub 加速，海外自动关闭；ipwho.is 不可用时默认按国内处理。", "Detect the current exit IP. Domestic routes enable GitHub acceleration, overseas routes disable it; ipwho.is failures use the domestic fallback.", "वर्तमान एग्ज़िट IP जाँचें। घरेलू मार्ग पर GitHub त्वरण चालू, विदेशी पर बंद; ipwho.is विफल होने पर घरेलू विकल्प।", "Detecta la IP de salida. Las rutas nacionales activan la aceleración y las internacionales la desactivan; si ipwho.is falla se usa el modo nacional.", "Détecte l’IP de sortie. Les routes nationales activent l’accélération GitHub, les routes internationales la désactivent ; en cas d’échec d’ipwho.is, le mode national est utilisé.", "يكشف IP الخروج. المسارات المحلية تفعّل تسريع GitHub والخارجية توقفه؛ عند فشل ipwho.is يُستخدم الوضع المحلي."),
    ("仅访问 ipwho.is，不发送账号、配置或本机文件。", "Only ipwho.is is contacted; no account, configuration, or local files are sent.", "केवल ipwho.is से संपर्क होता है; खाता, कॉन्फ़िग या स्थानीय फ़ाइल नहीं भेजी जाती।", "Solo se contacta con ipwho.is; no se envían cuentas, configuración ni archivos locales.", "Seul ipwho.is est contacté ; aucun compte, fichier ou configuration locale n’est envoyé.", "يُتصل بـ ipwho.is فقط؛ لا تُرسل حسابات أو إعدادات أو ملفات محلية."),
    ("例如 https://gh.meali.top/", "Example: https://gh.meali.top/", "उदाहरण: https://gh.meali.top/", "Ejemplo: https://gh.meali.top/", "Exemple : https://gh.meali.top/", "مثال: https://gh.meali.top/"),
    ("国内自动开启，海外自动关闭；仍可手动覆盖。下载失败时回退 GitHub 直连。", "Automatically on for domestic routes and off overseas; manual override remains available. Failed accelerated downloads fall back to GitHub.", "घरेलू में स्वतः चालू, विदेशी में बंद; मैन्युअल बदलाव संभव है। त्वरित डाउनलोड विफल होने पर GitHub पर लौटता है।", "Se activa en rutas nacionales y se desactiva en internacionales; puede cambiarse manualmente. Si falla la descarga acelerada se usa GitHub.", "Activation automatique en national, désactivation à l’international ; modification manuelle possible. En cas d’échec, retour à GitHub.", "يُفعّل تلقائيًا للمسارات المحلية ويُوقف للخارجية؛ يمكن التغيير يدويًا. عند فشل التسريع يعود إلى GitHub."),
    ("构建日志将在这里实时显示。", "Packaging logs will appear here in real time.", "पैकेजिंग लॉग यहाँ रीयलटाइम में दिखेंगे।", "Los registros de empaquetado aparecerán aquí en tiempo real.", "Les journaux d’empaquetage apparaîtront ici en temps réel.", "ستظهر سجلات الحزم هنا مباشرة."),
    ("编辑配置后即可一键整理输入并调用 packager。", "Edit the configuration, then prepare inputs and run packager in one step.", "कॉन्फ़िग बदलें, फिर एक चरण में इनपुट तैयार कर packager चलाएँ।", "Edita la configuración y ejecuta packager después de preparar las entradas.", "Modifiez la configuration, puis préparez les entrées et lancez packager.", "عدّل الإعدادات ثم جهّز المدخلات وشغّل packager."),
    ("本地未签名", "Unsigned locally", "स्थानीय रूप से अहस्ताक्षरित", "Sin firma local", "Non signé localement", "غير موقّع محليًا"),
    ("设置保存在本机，不影响 AIP config.toml。", "Settings are stored locally and do not modify AIP config.toml.", "सेटिंग्स स्थानीय रूप से सहेजी जाती हैं और AIP config.toml को नहीं बदलतीं।", "Los ajustes se guardan localmente y no modifican AIP config.toml.", "Les paramètres restent locaux et ne modifient pas AIP config.toml.", "تُحفظ الإعدادات محليًا ولا تغيّر AIP config.toml."),
    ("自动寻找 packager、stub、client、backend 与客户端 assets。", "Automatically find packager, stub, client, backend, and client assets.", "packager, stub, client, backend और क्लाइंट assets स्वतः खोजें।", "Busca automáticamente packager, stub, client, backend y recursos del cliente.", "Recherche automatiquement packager, stub, client, backend et ressources client.", "ابحث تلقائيًا عن packager وstub وclient وbackend وموارد العميل."),
    ("检测结果只填充输入路径，之后仍可逐个浏览并改成本机文件。", "Detection only fills input paths; you can still browse and replace them with local files.", "पहचान केवल पथ भरती है; बाद में स्थानीय फ़ाइलें चुन सकते हैं।", "La detección solo rellena rutas; después puede elegir archivos locales.", "La détection ne remplit que les chemins ; vous pouvez ensuite choisir des fichiers locaux.", "الكشف يملأ المسارات فقط، ويمكنك بعدها اختيار ملفات محلية."),
    ("设置和组件缓存位于用户数据目录，不写入 AIP 包。", "Settings and component caches live in the user data directory, not the AIP package.", "सेटिंग्स और घटक कैश उपयोगकर्ता डेटा फ़ोल्डर में हैं, AIP पैकेज में नहीं।", "Los ajustes y la caché viven en datos del usuario, no en el paquete AIP.", "Les paramètres et le cache résident dans les données utilisateur, pas dans le paquet AIP.", "تُحفظ الإعدادات وذاكرة المكونات في بيانات المستخدم لا في حزمة AIP."),
    ("已定位工作区：", "Workspace located: ", "वर्कस्पेस मिला: ", "Espacio de trabajo: ", "Espace de travail : ", "تم العثور على مساحة العمل: "),
    ("问题", "issues", "समस्याएँ", "problemas", "problèmes", "مشاكل"),
    ("出口 IP 尚未检测", "Exit IP not checked yet", "एग्ज़िट IP अभी जाँचा नहीं गया", "IP de salida sin comprobar", "IP de sortie non vérifiée", "لم يتم فحص IP الخروج بعد"),
    ("正在检测出口 IP...", "Checking exit IP...", "एग्ज़िट IP जाँचा जा रहा है...", "Comprobando IP de salida...", "Vérification de l’IP de sortie...", "جارٍ فحص IP الخروج..."),
    ("无法访问 ipwho.is，按国内处理", "ipwho.is unavailable; using domestic fallback", "ipwho.is उपलब्ध नहीं; घरेलू विकल्प", "ipwho.is no disponible; usando opción nacional", "ipwho.is indisponible ; repli national", "تعذر الوصول إلى ipwho.is؛ استخدام الخيار المحلي"),
    ("国内出口", "Domestic exit", "घरेलू एग्ज़िट", "Salida nacional", "Sortie nationale", "خروج محلي"),
    ("海外出口", "Overseas exit", "विदेशी एग्ज़िट", "Salida internacional", "Sortie internationale", "خروج دولي"),
    ("尚未检测", "Not checked", "अभी नहीं जाँचा", "Sin comprobar", "Non vérifiée", "لم يُفحص"),
    ("检测中", "Checking", "जाँच हो रही है", "Comprobando", "Vérification", "جارٍ الفحص"),
    ("国内 · 自动开启", "Domestic · auto on", "घरेलू · स्वतः चालू", "Nacional · automático", "National · auto", "محلي · تلقائي"),
    ("海外 · 自动关闭", "Overseas · auto off", "विदेशी · स्वतः बंद", "Internacional · automático", "International · auto", "دولي · تلقائي"),
    ("ipwho.is 不可用 · 默认国内", "ipwho.is unavailable · domestic fallback", "ipwho.is उपलब्ध नहीं · घरेलू", "ipwho.is no disponible · nacional", "ipwho.is indisponible · national", "ipwho.is غير متاح · محلي"),
    ("正在检测", "Checking", "जाँच जारी", "Comprobando", "Vérification", "جارٍ الفحص"),
    ("等待自动检测", "Waiting for auto detection", "स्वतः पहचान की प्रतीक्षा", "Esperando detección", "En attente de détection", "بانتظار الكشف التلقائي"),
    ("匹配", "Match", "मेल", "Coincidencia", "Correspondance", "مطابقة"),
    ("应用信息", "Application", "ऐप जानकारी", "Aplicación", "Application", "معلومات التطبيق"),
    ("安装默认值", "Installation defaults", "इंस्टॉल डिफ़ॉल्ट", "Valores de instalación", "Valeurs d’installation", "إعدادات التثبيت"),
    ("运行组件", "Runtime components", "रनटाइम घटक", "Componentes de ejecución", "Composants d’exécution", "مكونات التشغيل"),
    ("签名与打包", "Sign & package", "हस्ताक्षर और पैकेजिंग", "Firma y empaquetado", "Signature et empaquetage", "التوقيع والحزم"),
    ("设置", "Settings", "सेटिंग्स", "Ajustes", "Paramètres", "الإعدادات"),
    ("身份与外观", "Identity & appearance", "पहचान और रूप", "Identidad y apariencia", "Identité et apparence", "الهوية والمظهر"),
    ("安装行为", "Install behavior", "इंस्टॉल व्यवहार", "Comportamiento de instalación", "Comportement d’installation", "سلوك التثبيت"),
    ("市场、载荷与资源", "Market, payload & assets", "मार्केट, पेलोड और संसाधन", "Mercado, carga y recursos", "Marché, charge et ressources", "السوق والحمولة والموارد"),
    ("证书与输出", "Signing & output", "प्रमाणपत्र और आउटपुट", "Certificados y salida", "Certificats et sortie", "الشهادات والمخرجات"),
    ("出口 IP 与自动检测", "Exit IP & auto detection", "एग्ज़िट IP और स्वतः पहचान", "IP de salida y detección automática", "IP de sortie et détection automatique", "IP الخروج والكشف التلقائي"),
    ("编辑 AIP v1 的应用名称、图标与安装界面背景。", "Edit the AIP v1 app name, icon, and installer background.", "AIP v1 ऐप का नाम, आइकन और इंस्टॉलर पृष्ठभूमि बदलें।", "Edita el nombre, icono y fondo del instalador AIP v1.", "Modifiez le nom, l’icône et le fond de l’installateur AIP v1.", "عدّل اسم التطبيق وأيقونته وخلفية المثبّت في AIP v1."),
    ("设置安装器首次打开时的默认安装行为。", "Configure the installer's default behavior on first launch.", "इंस्टॉलर के पहले खुलने पर डिफ़ॉल्ट व्यवहार सेट करें।", "Configura el comportamiento inicial del instalador.", "Configurez le comportement initial de l’installateur.", "اضبط السلوك الافتراضي عند أول تشغيل للمثبّت."),
    ("从市场下载或导入本机组件，并整理 payload 与客户端资源。", "Download or import runtime components, then prepare the payload and client assets.", "मार्केट से डाउनलोड करें या स्थानीय घटक आयात करें, फिर payload और क्लाइंट संसाधन तैयार करें।", "Descarga o importa componentes y prepara la carga útil y los recursos del cliente.", "Téléchargez ou importez les composants, puis préparez la charge utile et les ressources client.", "نزّل المكونات أو استوردها، ثم جهّز الحمولة وموارد العميل."),
    ("管理 GitHub 加速、出口 IP 自动检测与本机组件定位。", "Manage GitHub acceleration, exit IP detection, and local component discovery.", "GitHub त्वरण, एग्ज़िट IP पहचान और स्थानीय घटक खोज प्रबंधित करें।", "Gestiona la aceleración de GitHub, la IP de salida y la detección local.", "Gérez l’accélération GitHub, l’IP de sortie et la détection locale.", "أدر تسريع GitHub وكشف IP الخروج والمكونات المحلية."),
    ("配置就绪", "Ready", "तैयार", "Listo", "Prêt", "جاهز"),
    ("未保存", "Unsaved", "सहेजा नहीं गया", "Sin guardar", "Non enregistré", "غير محفوظ"),
    ("本机设置", "Local settings", "स्थानीय सेटिंग्स", "Ajustes locales", "Paramètres locaux", "إعدادات محلية"),
    ("准备输入", "Preparing", "तैयारी हो रही है", "Preparando", "Préparation", "جارٍ التحضير"),
    ("正在打包", "Packaging", "पैकेज बन रहा है", "Empaquetando", "Empaquetage", "جارٍ الحزم"),
    ("构建成功", "Build succeeded", "बिल्ड सफल", "Compilación correcta", "Build réussi", "نجح البناء"),
    ("构建失败", "Build failed", "बिल्ड विफल", "Error de compilación", "Échec du build", "فشل البناء"),
    ("上一步", "Back", "पिछला", "Atrás", "Précédent", "السابق"),
    ("下一步", "Next", "अगला", "Siguiente", "Suivant", "التالي"),
    ("工作流程", "Workflow", "वर्कफ़्लो", "Flujo de trabajo", "Flux de travail", "سير العمل"),
    ("Windows 10 / 11", "Windows 10 / 11", "Windows 10 / 11", "Windows 10 / 11", "Windows 10 / 11", "Windows 10 / 11"),
    ("单文件 · Windows", "Single-file · Windows", "एकल फ़ाइल · Windows", "Archivo único · Windows", "Fichier unique · Windows", "ملف واحد · Windows"),
    ("构建状态", "Build status", "बिल्ड स्थिति", "Estado de compilación", "État du build", "حالة البناء"),
    ("实时", "Live", "लाइव", "En vivo", "En direct", "مباشر"),
    ("打包日志", "Packaging log", "पैकेजिंग लॉग", "Registro de empaquetado", "Journal d’empaquetage", "سجل الحزم"),
    ("等待构建", "Waiting", "प्रतीक्षा", "En espera", "En attente", "في الانتظار"),
    ("空闲", "Idle", "निष्क्रिय", "Inactivo", "Inactif", "خامل"),
    ("成功", "Success", "सफल", "Correcto", "Réussi", "نجاح"),
    ("失败", "Failed", "विफल", "Error", "Échec", "فشل"),
    ("应用", "Application", "एप्लिकेशन", "Aplicación", "Application", "التطبيق"),
    ("安装", "Install", "इंस्टॉल", "Instalar", "Installer", "تثبيت"),
    ("校验", "Validation", "सत्यापन", "Validación", "Validation", "التحقق"),
    ("签名", "Signing", "हस्ताक्षर", "Firma", "Signature", "التوقيع"),
    ("输入", "Inputs", "इनपुट", "Entradas", "Entrées", "المدخلات"),
    ("行", "lines", "पंक्तियाँ", "líneas", "lignes", "أسطر"),
    ("载入配置", "Load config", "कॉन्फ़िग लोड करें", "Cargar configuración", "Charger la configuration", "تحميل الإعدادات"),
    ("保存配置", "Save config", "कॉन्फ़िग सहेजें", "Guardar configuración", "Enregistrer la configuration", "حفظ الإعدادات"),
    ("验证", "Validate", "सत्यापित करें", "Validar", "Valider", "تحقق"),
    ("开始打包", "Build package", "पैकेज बनाएँ", "Crear paquete", "Créer le paquet", "أنشئ الحزمة"),
    ("正在打包…", "Packaging…", "पैकेज बन रहा है…", "Empaquetando…", "Empaquetage…", "جارٍ الحزم…"),
    ("准备就绪", "Ready", "तैयार", "Listo", "Prêt", "جاهز"),
    ("应用身份", "App identity", "ऐप पहचान", "Identidad de la aplicación", "Identité de l’application", "هوية التطبيق"),
    ("安装界面背景", "Installer background", "इंस्टॉलर पृष्ठभूमि", "Fondo del instalador", "Fond de l’installateur", "خلفية المثبّت"),
    ("应用名称", "App name", "ऐप नाम", "Nombre de la aplicación", "Nom de l’application", "اسم التطبيق"),
    ("应用图标（可选）", "App icon (optional)", "ऐप आइकन (वैकल्पिक)", "Icono de la aplicación (opcional)", "Icône de l’application (facultatif)", "أيقونة التطبيق (اختياري)"),
    ("默认白色", "Default white", "डिफ़ॉल्ट सफ़ेद", "Blanco predeterminado", "Blanc par défaut", "أبيض افتراضي"),
    ("图片", "Image", "छवि", "Imagen", "Image", "صورة"),
    ("纯色", "Solid color", "ठोस रंग", "Color sólido", "Couleur unie", "لون ثابت"),
    ("系统材质", "System material", "सिस्टम सामग्री", "Material del sistema", "Matériau système", "مادة النظام"),
    ("安装位置", "Install location", "इंस्टॉल स्थान", "Ubicación de instalación", "Emplacement d’installation", "موقع التثبيت"),
    ("快捷方式", "Shortcuts", "शॉर्टकट", "Accesos directos", "Raccourcis", "الاختصارات"),
    ("创建开始菜单文件夹", "Create Start Menu folder", "स्टार्ट मेनू फ़ोल्डर बनाएँ", "Crear carpeta en Inicio", "Créer un dossier dans le menu Démarrer", "إنشاء مجلد في قائمة ابدأ"),
    ("创建桌面快捷方式", "Create desktop shortcut", "डेस्कटॉप शॉर्टकट बनाएँ", "Crear acceso directo en el escritorio", "Créer un raccourci sur le bureau", "إنشاء اختصار على سطح المكتب"),
    ("AIP 安全边界", "AIP security boundary", "AIP सुरक्षा सीमा", "Límite de seguridad AIP", "Frontière de sécurité AIP", "حد الأمان AIP"),
    ("组件市场", "Component marketplace", "घटक मार्केट", "Mercado de componentes", "Marché des composants", "سوق المكونات"),
    ("刷新市场", "Refresh market", "मार्केट रीफ़्रेश करें", "Actualizar mercado", "Actualiser le marché", "تحديث السوق"),
    ("刷新中…", "Refreshing…", "रीफ़्रेश हो रहा है…", "Actualizando…", "Actualisation…", "جارٍ التحديث…"),
    ("选择市场组件后会自动填入下方运行组件路径。", "Selecting a market component fills the runtime paths below.", "मार्केट घटक चुनने पर नीचे रनटाइम पथ भर दिए जाएँगे।", "Al seleccionar un componente se rellenan las rutas de ejecución.", "La sélection d’un composant remplit les chemins d’exécution ci-dessous.", "اختيار مكوّن من السوق يملأ مسارات التشغيل أدناه."),
    ("使用缓存", "Use cached", "कैश उपयोग करें", "Usar caché", "Utiliser le cache", "استخدام المخزون"),
    ("已安装", "Installed", "इंस्टॉल है", "Instalado", "Installé", "مثبّت"),
    ("下载并使用", "Download and use", "डाउनलोड और उपयोग करें", "Descargar y usar", "Télécharger et utiliser", "نزّل واستخدم"),
    ("下载中…", "Downloading…", "डाउनलोड हो रहा है…", "Descargando…", "Téléchargement…", "جارٍ التنزيل…"),
    ("项目主页", "Project page", "प्रोजेक्ट पेज", "Página del proyecto", "Page du projet", "صفحة المشروع"),
    ("贡献说明", "Contribution guide", "योगदान गाइड", "Guía de contribución", "Guide de contribution", "دليل المساهمة"),
    ("应用后仍可改成本机路径。", "You can still switch to a local path afterwards.", "लागू करने के बाद स्थानीय पथ चुन सकते हैं।", "Después puede usar una ruta local.", "Vous pouvez ensuite choisir un chemin local.", "يمكنك اختيار مسار محلي بعد التطبيق."),
    ("重新定位", "Detect again", "फिर खोजें", "Detectar de nuevo", "Détecter à nouveau", "إعادة الكشف"),
    ("导入自定义", "Import custom", "कस्टम आयात करें", "Importar personalizado", "Importer personnalisé", "استيراد مخصص"),
    ("网络设置", "Network settings", "नेटवर्क सेटिंग्स", "Ajustes de red", "Paramètres réseau", "إعدادات الشبكة"),
    ("构建目录", "Build directory", "बिल्ड फ़ोल्डर", "Directorio de compilación", "Dossier de build", "مجلد البناء"),
    ("浏览", "Browse", "ब्राउज़ करें", "Examinar", "Parcourir", "استعراض"),
    ("载荷与客户端资源", "Payload and client assets", "पेलोड और क्लाइंट संसाधन", "Carga útil y recursos del cliente", "Charge utile et ressources client", "الحمولة وموارد العميل"),
    ("签名方式", "Signing method", "हस्ताक्षर विधि", "Método de firma", "Méthode de signature", "طريقة التوقيع"),
    ("签名细节", "Signing details", "हस्ताक्षर विवरण", "Detalles de firma", "Détails de signature", "تفاصيل التوقيع"),
    ("打包器与输出", "Packager and output", "पैकेजर और आउटपुट", "Empaquetador y salida", "Empaqueteur et sortie", "الحازم والمخرجات"),
    ("覆盖已有输出", "Overwrite existing output", "मौजूदा आउटपुट बदलें", "Sobrescribir salida", "Remplacer la sortie", "استبدال المخرج"),
    ("出口 IP 与下载线路", "Exit IP and download route", "एग्ज़िट IP और डाउनलोड मार्ग", "IP de salida y ruta de descarga", "IP de sortie et route de téléchargement", "IP الخروج ومسار التنزيل"),
    ("当前出口 IP", "Current exit IP", "वर्तमान एग्ज़िट IP", "IP de salida actual", "IP de sortie actuelle", "IP الخروج الحالي"),
    ("重新检测出口 IP", "Detect exit IP again", "एग्ज़िट IP फिर जाँचें", "Volver a detectar IP", "Redétecter l’IP", "إعادة كشف IP الخروج"),
    ("下载加速前缀", "Download acceleration prefix", "डाउनलोड त्वरण उपसर्ग", "Prefijo de aceleración", "Préfixe d’accélération", "بادئة تسريع التنزيل"),
    ("使用 GitHub 下载加速", "Use GitHub download acceleration", "GitHub डाउनलोड त्वरण उपयोग करें", "Usar aceleración de GitHub", "Utiliser l’accélération GitHub", "استخدام تسريع GitHub"),
    ("保存网络设置", "Save network settings", "नेटवर्क सेटिंग्स सहेजें", "Guardar ajustes de red", "Enregistrer les paramètres réseau", "حفظ إعدادات الشبكة"),
    ("立即自动检测", "Run auto detection", "तुरंत स्वतः पहचानें", "Detección automática ahora", "Lancer la détection", "تشغيل الكشف التلقائي"),
    ("退出", "Exit", "बाहर निकलें", "Salir", "Quitter", "خروج"),
    ("返回运行组件", "Back to runtime components", "रनटाइम घटकों पर लौटें", "Volver a componentes", "Retour aux composants", "العودة إلى مكونات التشغيل"),
    ("工作区自动定位", "Workspace auto discovery", "वर्कस्पेस स्वतः खोज", "Detección automática del espacio", "Détection automatique de l’espace", "الكشف التلقائي عن مساحة العمل"),
    ("重新自动定位组件", "Detect components again", "घटक फिर खोजें", "Volver a detectar componentes", "Redétecter les composants", "إعادة كشف المكونات"),
    ("本机数据", "Local data", "स्थानीय डेटा", "Datos locales", "Données locales", "البيانات المحلية"),
    ("设置文件", "Settings file", "सेटिंग्स फ़ाइल", "Archivo de ajustes", "Fichier de paramètres", "ملف الإعدادات"),
    ("组件缓存", "Component cache", "घटक कैश", "Caché de componentes", "Cache des composants", "ذاكرة المكونات"),
    ("市场目录", "Market index", "मार्केट सूचकांक", "Índice del mercado", "Index du marché", "فهرس السوق"),
    ("界面语言", "Interface language", "इंटरफ़ेस भाषा", "Idioma de la interfaz", "Langue de l’interface", "لغة الواجهة"),
    ("语言切换会立即生效，并保存在本机设置中。", "Language changes apply immediately and are saved locally.", "भाषा तुरंत बदलती है और स्थानीय रूप से सहेजी जाती है।", "El idioma se aplica al instante y se guarda localmente.", "La langue s’applique immédiatement et est enregistrée localement.", "يُطبّق تغيير اللغة فورًا ويُحفظ محليًا."),
    ("国内", "Domestic", "घरेलू", "Nacional", "National", "محلي"),
    ("海外", "Overseas", "विदेशी", "Internacional", "International", "خارجي"),
    ("自动开启", "Auto on", "स्वतः चालू", "Activación automática", "Activation auto", "تشغيل تلقائي"),
    ("自动关闭", "Auto off", "स्वतः बंद", "Desactivación automática", "Désactivation auto", "إيقاف تلقائي"),
    ("已找到", "Found", "मिला", "Encontrado", "Trouvé", "تم العثور عليه"),
    ("未找到", "Not found", "नहीं मिला", "No encontrado", "Introuvable", "غير موجود"),
    ("将创建", "Will be created", "बनाया जाएगा", "Se creará", "Sera créé", "سيتم إنشاؤه"),
    ("待生成", "Not generated", "अभी नहीं बना", "Pendiente", "À générer", "لم يُنشأ"),
    ("请选择构建目录", "Select build directory", "बिल्ड निर्देशिका चुनें", "Seleccionar directorio de compilación", "Sélectionner le dossier de build", "اختر مجلد البناء"),
    ("构建路径不是目录", "Build path is not a directory", "बिल्ड पथ निर्देशिका नहीं है", "La ruta de compilación no es un directorio", "Le chemin de build n’est pas un dossier", "مسار البناء ليس مجلدًا"),
    ("客户端资源路径不是目录", "Client assets path is not a directory", "क्लाइंट संसाधन पथ निर्देशिका नहीं है", "La ruta de recursos del cliente no es un directorio", "Le chemin des ressources client n’est pas un dossier", "مسار موارد العميل ليس مجلدًا"),
    ("请选择输出文件", "Select output file", "आउटपुट फ़ाइल चुनें", "Seleccionar archivo de salida", "Sélectionner le fichier de sortie", "اختر ملف الإخراج"),
    ("输出文件必须使用 .exe 扩展名", "Output file must use the .exe extension", "आउटपुट फ़ाइल का एक्सटेंशन .exe होना चाहिए", "El archivo de salida debe usar la extensión .exe", "Le fichier de sortie doit utiliser l’extension .exe", "يجب أن يستخدم ملف الإخراج امتداد .exe"),
    ("输出路径不能是目录", "Output path cannot be a directory", "आउटपुट पथ निर्देशिका नहीं हो सकता", "La ruta de salida no puede ser un directorio", "Le chemin de sortie ne peut pas être un dossier", "لا يمكن أن يكون مسار الإخراج مجلدًا"),
    ("输出文件已存在；请启用覆盖选项", "Output file already exists; enable overwrite", "आउटपुट फ़ाइल पहले से मौजूद है; ओवरराइट सक्षम करें", "El archivo de salida ya existe; activa sobrescribir", "Le fichier de sortie existe déjà ; activez l’écrasement", "ملف الإخراج موجود بالفعل؛ فعّل الاستبدال"),
    ("输出文件必须位于构建目录之外", "Output file must be outside the build directory", "आउटपुट फ़ाइल बिल्ड निर्देशिका के बाहर होनी चाहिए", "El archivo de salida debe estar fuera del directorio de compilación", "Le fichier de sortie doit être hors du dossier de build", "يجب أن يكون ملف الإخراج خارج مجلد البناء"),
    ("证书指纹必须是 40 个十六进制字符", "Certificate thumbprint must be 40 hexadecimal characters", "प्रमाणपत्र थंबप्रिंट 40 हेक्साडेसिमल अक्षरों का होना चाहिए", "La huella del certificado debe tener 40 caracteres hexadecimales", "L’empreinte du certificat doit contenir 40 caractères hexadécimaux", "يجب أن تتكون بصمة الشهادة من 40 حرفًا سداسيًا عشريًا"),
    ("PFX 证书", "PFX certificate", "PFX प्रमाणपत्र", "Certificado PFX", "Certificat PFX", "شهادة PFX"),
    ("请填写保存 PFX 密码的环境变量名", "Enter the environment variable that stores the PFX password", "PFX पासवर्ड रखने वाले एनवायरनमेंट वेरिएबल का नाम दर्ज करें", "Introduce la variable de entorno que guarda la contraseña PFX", "Saisissez la variable d’environnement contenant le mot de passe PFX", "أدخل اسم متغير البيئة الذي يخزن كلمة مرور PFX"),
    ("时间戳地址必须是 http:// 或 https:// URL", "Timestamp URL must use http:// or https://", "टाइमस्टैम्प URL को http:// या https:// होना चाहिए", "La URL de sello de tiempo debe usar http:// o https://", "L’URL d’horodatage doit utiliser http:// ou https://", "يجب أن يستخدم عنوان URL للطابع الزمني http:// أو https://"),
    ("signtool.exe 路径不存在", "signtool.exe path does not exist", "signtool.exe पथ मौजूद नहीं है", "La ruta de signtool.exe no existe", "Le chemin de signtool.exe n’existe pas", "مسار signtool.exe غير موجود"),
    ("请选择", "Select", "चुनें", "Seleccionar", "Sélectionner", "اختر"),
    (" 不存在或不是文件", " does not exist or is not a file", " मौजूद नहीं है या फ़ाइल नहीं है", " no existe o no es un archivo", " n’existe pas ou n’est pas un fichier", " غير موجود أو ليس ملفًا"),
    ("环境变量 ", "Environment variable ", "एनवायरनमेंट वेरिएबल ", "Variable de entorno ", "Variable d’environnement ", "متغير البيئة "),
    (" 尚未设置", " is not set", " सेट नहीं है", " no está definida", " n’est pas défini", " غير معيّن"),
    ("图标文件无效：", "Invalid icon file: ", "अमान्य आइकन फ़ाइल: ", "Archivo de icono no válido: ", "Fichier d’icône non valide : ", "ملف الأيقونة غير صالح: "),
    ("背景图片无效：", "Invalid background image: ", "अमान्य पृष्ठभूमि छवि: ", "Imagen de fondo no válida: ", "Image d’arrière-plan non valide : ", "صورة الخلفية غير صالحة: "),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_languages_have_native_names() {
        for language in Language::ALL {
            assert!(!language.native_name().is_empty());
            assert!(!language.code().is_empty());
        }
    }

    fn contains_han(value: &str) -> bool {
        value
            .chars()
            .any(|ch| ('\u{3400}'..='\u{9fff}').contains(&ch))
    }

    #[test]
    fn non_chinese_validation_messages_do_not_leak_chinese() {
        let messages = [
            "请选择构建目录",
            "构建路径不是目录",
            "客户端资源路径不是目录",
            "请选择输出文件",
            "输出文件必须使用 .exe 扩展名",
            "输出路径不能是目录",
            "输出文件已存在；请启用覆盖选项",
            "输出文件必须位于构建目录之外",
            "证书指纹必须是 40 个十六进制字符",
            "PFX 证书",
            "请填写保存 PFX 密码的环境变量名",
            "时间戳地址必须是 http:// 或 https:// URL",
            "signtool.exe 路径不存在",
            "请选择PFX 证书",
            "stub.exe 不存在或不是文件",
            "环境变量 AIP_PFX_PASSWORD 尚未设置",
            "图标文件无效：bad image",
            "背景图片无效：bad image",
            "应用名称不能超过 128 个字符",
            "默认安装位置不能是Windows 目录：C:\\Windows",
        ];
        for language in [
            Language::En,
            Language::Hi,
            Language::Es,
            Language::Fr,
            Language::Ar,
        ] {
            for message in messages {
                let translated = tr_lang(message, language);
                assert!(
                    !contains_han(&translated),
                    "{message:?} leaked Chinese in {language:?}: {translated:?}"
                );
            }
        }
    }

    #[test]
    fn technical_messages_fall_back_to_english() {
        assert_eq!(
            tr_lang("正在读取 jsDelivr 更新清单和 SHA-256...", Language::Es),
            "Reading the jsDelivr update manifest and SHA-256..."
        );
        assert_eq!(
            tr_lang("环境变量 AIP_PFX_PASSWORD 尚未设置", Language::Es),
            "Environment variable AIP_PFX_PASSWORD is not set"
        );
    }

    #[test]
    fn translates_known_ui_text() {
        assert_eq!(tr_lang("应用信息", Language::En), "Application");
        assert_eq!(tr_lang("应用信息", Language::Es), "Aplicación");
        assert_eq!(tr_lang("应用信息", Language::Ar), "معلومات التطبيق");
    }
}
