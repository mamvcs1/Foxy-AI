<div align="center">

<img src="docs/foxy-ai-banner.svg" alt="FOXY AI — Your intelligent workspace" width="100%">

<br/>

**A cross-platform AI workspace built with Rust and Dioxus.**
<br/>
One project for desktop and mobile, shaped by the design language and build workflow of X-VPN.

<br/>

![Rust](https://img.shields.io/badge/rust-2021-b7410e?style=flat-square&logo=rust&logoColor=white)
![Dioxus](https://img.shields.io/badge/dioxus-0.7-1d4ed8?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-22c55e?style=flat-square)
![CI](https://img.shields.io/github/actions/workflow/status/mamvcs1/Foxy-AI/ci.yml?branch=feat%2Fcross-platform-foundation&style=flat-square&label=CI)

[English](#english) &nbsp;·&nbsp; [فارسی](#فارسی)

</div>

---

<a id="english"></a>

# English

## What is FOXY AI?

FOXY AI is an AI assistant project designed around one shared Rust/Dioxus application for desktop and mobile platforms. Its interface takes inspiration from the visual system of [X-VPN](https://github.com/mamvcs1/x-vpn): familiar surfaces, compact controls, smooth transitions and a theme model that can be shared across the app.

The long-term goal is to bring chat, conversation history, local memory and reference files into one private, local-first workspace, with optional online backup.

> **Project status:** early scaffold. The current repository contains the first UI foundation and theme controls. The AI provider, persistent storage, memory, file retrieval and release packages are not implemented yet. See the [platform support notes](docs/PLATFORM_SUPPORT.md) for what is—and is not—verified.

## Design system

FOXY AI follows the three independent appearance axes established by X-VPN:

| Axis | Options |
|---|---|
| Style | Classic · Teal |
| Appearance | Dark · Light |
| Palette | Default · Lavender · Fuchsia · Cobalt · Persimmon · Lime · Butter |

That gives **28 possible theme combinations**. The intention is to keep the same theme choices available throughout the app instead of creating a separate visual style for the AI screen.

The shared UI foundation also accounts for responsive layouts, mobile safe areas and reduced-motion preferences.

## Planned features

| Area | Planned behavior |
|---|---|
| AI chat | OpenAI-compatible provider adapter, streaming responses, cancel/retry and configurable model endpoint |
| Conversations | Multiple chats, searchable history, rename, delete and export |
| Local memory | User-editable memory with clear controls and local persistence |
| Reference files | Add supported text/code documents and retrieve relevant excerpts into a conversation |
| Import / export | Versioned JSON backup for conversations and memory |
| Optional sync | Encrypted/authenticated sync through a server-side service and Supabase Row Level Security |
| Themes | All 28 X-VPN-inspired combinations, shared across screens |
| Platform integration | Native file pickers, secure credential storage and platform-specific lifecycle handling |

No provider API key, Supabase service-role key or other private server secret will be embedded in a distributed client.

## Platform targets

| Platform | Intended delivery | Compatibility status |
|---|---|---|
| Windows 10 / 11 | Native desktop app | Planned; not yet release-tested |
| Windows 7 | Legacy browser / PWA route first | Not yet tested; native desktop support is not promised |
| Linux | Native desktop package, AppImage where practical | Planned; distro/runtime testing pending |
| macOS | Intel and Apple Silicon builds | Planned; requires macOS build and runtime testing |
| Android | APK | Planned; minimum Android version and supported CPU ABIs are not finalized |
| iOS / iPadOS | Native mobile build | Planned; requires Xcode, signing and device testing |

A successful compile alone does not establish platform support. A platform will be marked supported only after its package launches and core flows are tested on a real device or virtual machine.

**Windows 7 note:** current embedded WebView runtimes are not a dependable Windows 7 target. The initial compatibility route is therefore a browser/PWA build, subject to testing with a suitable legacy browser. A native Windows 7 installer will only be claimed if its complete runtime stack is verified.

## How it fits together

```mermaid
flowchart TD
    UI["Dioxus interface"] --> APP["Application core"]
    APP --> CHAT["Chat and streaming"]
    APP --> LOCAL["Local conversations and memory"]
    APP --> FILES["Reference-file retrieval"]
    APP --> EXPORT["JSON import / export"]
    APP -. optional authenticated sync .-> SYNC["Sync service / Supabase"]
    APP --> PLATFORM["Platform adapters"]
    PLATFORM --> DESKTOP["Windows · Linux · macOS"]
    PLATFORM --> MOBILE["Android · iOS / iPadOS"]
```

The application is intended to remain local-first. Online backup is optional and must pass through an authenticated server-side boundary; clients must never contain a Supabase service-role credential.

## Build from source

You need a Rust toolchain and the Dioxus CLI matching the project's 0.7 line.

```bash
git clone https://github.com/mamvcs1/Foxy-AI.git
cd Foxy-AI

cargo install dioxus-cli --version 0.7.10 --locked

# Check Rust formatting
cargo fmt --all -- --check

# Start the desktop development build
dx serve --platform desktop
```

The initial CI workflow runs formatting checks and desktop compile checks on Linux, Windows and macOS. Mobile packaging, signed installers and release publishing will be added after the platform adapters are implemented and tested.

## Repository map

```text
src/main.rs                  Dioxus application entry and initial chat UI
assets/main.css              Shared theme tokens and responsive styling
docs/foxy-ai-banner.svg      FOXY AI repository banner
docs/ARCHITECTURE.md         Application layers and security boundaries
docs/PLATFORM_SUPPORT.md     Platform targets and compatibility policy
.github/workflows/ci.yml     GitHub Actions validation workflow
```

## Development workflow

The project borrows the practical workflow pattern used by X-VPN:

1. Keep the default branch stable.
2. Develop features in focused branches.
3. Run formatting and CI checks on pushes and pull requests.
4. Add platform build jobs only when their dependencies and toolchains are ready.
5. Publish release artifacts only after runtime smoke tests pass.

The current working branch is `feat/cross-platform-foundation`. This is a development branch, not a production release.

## Contributing

Issues and pull requests are welcome. Before opening a pull request, run:

```bash
cargo fmt --all -- --check
cargo check --features desktop
```

## License

MIT. See [LICENSE](LICENSE).

<div align="right"><a href="#english">⬆ Back to top</a></div>

---

<a id="فارسی"></a>

<div dir="rtl" align="right">

# فارسی

## FOXY AI چیست؟

FOXY AI پروژه یک دستیار هوش مصنوعی چندسکویی است که با یک کدبیس مشترک Rust و Dioxus برای دسکتاپ و موبایل توسعه داده می‌شود. طراحی آن از زبان بصری پروژه [X-VPN](https://github.com/mamvcs1/x-vpn) الهام می‌گیرد؛ یعنی پنل‌های منظم، کنترل‌های جمع‌وجور، انیمیشن‌های نرم و سیستم تم یکپارچه.

هدف نهایی، ساخت یک فضای کاری هوشمند با چت، تاریخچه گفتگو، حافظه محلی و فایل‌های مرجع است؛ همراه با امکان پشتیبان‌گیری آنلاین به‌صورت اختیاری.

> **وضعیت پروژه:** نسخه اولیه اسکلت پروژه است. رابط اولیه و کنترل‌های تم در مخزن قرار دارند؛ اتصال مدل هوش مصنوعی، ذخیره‌سازی پایدار، حافظه، بازیابی فایل‌ها و بسته‌های نصب هنوز پیاده‌سازی نشده‌اند. جزئیات در [وضعیت پلتفرم‌ها](docs/PLATFORM_SUPPORT.md) آمده است.

## سیستم طراحی و تم‌ها

سیستم ظاهری FOXY AI از سه محور مستقل X-VPN پیروی می‌کند:

| بخش | گزینه‌ها |
|---|---|
| سبک | Classic و Teal |
| حالت نمایش | Dark و Light |
| پالت رنگی | پیش‌فرض، Lavender، Fuchsia، Cobalt، Persimmon، Lime و Butter |

در مجموع **۲۸ ترکیب تم** خواهیم داشت. این انتخاب‌ها باید در تمام بخش‌های برنامه یکسان باشند و صفحه هوش مصنوعی تم جداگانه‌ای نداشته باشد.

طراحی واکنش‌گرا، فضای امن نمایشگر موبایل و احترام به تنظیمات کاهش انیمیشن سیستم نیز در نظر گرفته شده‌اند.

## قابلیت‌های برنامه‌ریزی‌شده

- چت هوش مصنوعی با پاسخ‌دهی تدریجی، لغو و تلاش مجدد.
- مدیریت چند گفتگو و تاریخچه قابل جستجو.
- حافظه محلی قابل مشاهده، ویرایش و حذف.
- افزودن فایل‌های متنی و کدنویسی به‌عنوان منبع مرجع.
- خروجی و بازیابی تاریخچه و حافظه با فایل JSON.
- پشتیبان‌گیری آنلاین اختیاری با احراز هویت و سیاست‌های امنیتی سمت سرور.
- استفاده از تمام تم‌ها در همه صفحه‌ها.
- اتصال به امکانات بومی هر سیستم‌عامل، مانند انتخاب فایل و ذخیره امن اطلاعات.

کلیدهای خصوصی سرویس‌ها نباید داخل نسخه قابل نصب برنامه قرار بگیرند.

## سیستم‌عامل‌های هدف

| سیستم‌عامل | روش انتشار موردنظر | وضعیت |
|---|---|---|
| ویندوز ۱۰ و ۱۱ | برنامه دسکتاپ | برنامه‌ریزی‌شده |
| ویندوز ۷ | نسخه وب یا PWA سازگار | هنوز آزمایش نشده |
| لینوکس | نسخه دسکتاپ و در صورت امکان AppImage | برنامه‌ریزی‌شده |
| macOS اینتل و Apple Silicon | نسخه دسکتاپ | برنامه‌ریزی‌شده |
| اندروید | APK | حداقل نسخه هنوز تعیین نشده |
| iOS و iPadOS | نسخه موبایل | نیازمند Xcode و امضای اپل |

صرفاً کامپایل شدن برنامه به معنی پشتیبانی قطعی نیست؛ هر سیستم‌عامل باید با اجرای واقعی و آزمایش قابلیت‌های اصلی تأیید شود.

**نکته ویندوز ۷:** موتورهای WebView جدید برای این ویندوز قابل اتکا نیستند؛ بنابراین ابتدا مسیر نسخه وب/PWA را بررسی می‌کنیم. پشتیبانی بومی فقط پس از آزمایش کامل اعلام خواهد شد.

## ساختار پروژه

```text
src/main.rs                  ورودی برنامه و رابط اولیه چت
assets/main.css              سیستم تم و طراحی واکنش‌گرا
docs/foxy-ai-banner.svg      بنر اختصاصی FOXY AI
docs/ARCHITECTURE.md         معماری و مرزهای امنیتی
docs/PLATFORM_SUPPORT.md     سازگاری سیستم‌عامل‌ها
.github/workflows/ci.yml     گردش‌کار بررسی خودکار
```

## ساخت از سورس

```bash
git clone https://github.com/mamvcs1/Foxy-AI.git
cd Foxy-AI

cargo install dioxus-cli --version 0.7.10 --locked
cargo fmt --all -- --check
dx serve --platform desktop
```

## گردش‌کار توسعه

الگوی توسعه از تجربه مخزن X-VPN الهام می‌گیرد:

۱. شاخه اصلی پایدار نگه داشته می‌شود.

۲. قابلیت‌ها در شاخه‌های جداگانه توسعه پیدا می‌کنند.

۳. تغییرات با GitHub Actions بررسی می‌شوند.

۴. برای هر سیستم‌عامل، پس از آماده شدن ابزارها و وابستگی‌ها، مرحله Build اضافه می‌شود.

۵. انتشار نسخه فقط پس از آزمایش واقعی انجام می‌شود.

شاخه توسعه فعلی `feat/cross-platform-foundation` است و هنوز نسخه انتشار عمومی محسوب نمی‌شود.

## مشارکت و مجوز

گزارش مشکل و Pull Request خوش‌آمد است.

مجوز پروژه MIT است؛ جزئیات در فایل [LICENSE](LICENSE) قرار دارد.

<a href="#فارسی">⬆ بازگشت به بالا</a>

</div>
