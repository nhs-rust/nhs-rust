# Locale status

Updated 2026-12-08. Content lives in `locales/<code>/`: a home page (`index.md`) and two topics, each with `index.md`, a `README.md` symlink, and a `.locale-peer-id` file.

| Locale | Language | Home | Topic: nhs-dmd | Topic: dm+d research notes | Source |
|---|---|---|---|---|---|
| en-us | English (US) | done | `nhs-dmd` | `dmd-research-notes` | canonical |
| en-001 | English (World) | done | `nhs-dmd` | `dmd-research-notes` | en-us, British spelling |
| en-gb | English (UK) | done | `nhs-dmd` | `dmd-research-notes` | en-us, British spelling |
| zh-cn | 中文 (中国) | done | `nhs-药品与器械字典` | `dmd-研究笔记` | translation |
| zh-001 | 中文 (世界) | done | `nhs-药品与器械字典` | `dmd-研究笔记` | copy of zh-cn |
| hi-in | हिन्दी (भारत) | done | `nhs-औषधि-और-उपकरण-शब्दकोश` | `dmd-शोध-टिप्पणियाँ` | translation |
| hi-001 | हिन्दी (विश्व) | done | `nhs-औषधि-और-उपकरण-शब्दकोश` | `dmd-शोध-टिप्पणियाँ` | copy of hi-in |
| cy-gb | Cymraeg (DU) | done | `nhs-geiriadur-meddyginiaethau-a-dyfeisiau` | `nodiadau-ymchwil-dmd` | translation |
| cy-001 | Cymraeg (Byd) | done | `nhs-geiriadur-meddyginiaethau-a-dyfeisiau` | `nodiadau-ymchwil-dmd` | copy of cy-gb |
| ar-eg | العربية (مصر) | done | `nhs-قاموس-الأدوية-والأجهزة` | `ملاحظات-بحث-dmd` | translation (Modern Standard Arabic) |
| ar-001 | العربية (العالم) | done | `nhs-قاموس-الأدوية-والأجهزة` | `ملاحظات-بحث-dmd` | copy of ar-eg |

Peer ids:

- Home: `bcfa0d10f587e17918e63d66035e7e54`
- nhs-dmd: `165808d6b642948539a5aaa82a0fd660`
- dm+d research notes: `f3df8151611ba2531648e65854ed3e1e`

Deferred (2026-12-08): the other 35 languages in `locales.tsv`. Translate them only when asked.

Website: `nhs-rust.github.io/` renders every locale at `/locales/<code>/` and `/locales/<code>/topics/<slug>/`, with labels in `src/lib/locales.ts`, UI strings in `src/lib/i18n.ts`, the Lily `PickerBar`, `/sitemap.xml`, and `/locales/<code>/sitemap.xml`. It publishes via `make publish`; see `spec/monorepo-github-pages/index.md`.
