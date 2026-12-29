# Locale status

Updated 2026-12-29. Content lives in `locales/<code>/`: a home page (`index.md`) and seven topics, each with `index.md`, a `README.md` symlink, and a `.locale-peer-id` file.

| Locale | Language | Home | Topic: nhs-dmd | Topic: dm+d research notes | Topic: nhs-trud | Topic: nhs-ods | Topic: nhs-epd | Topic: nhs-cli | Topic: nhs-fake | Source |
|---|---|---|---|---|---|---|---|---|---|---|
| en-us | English (US) | done | `nhs-dmd` | `dmd-research-notes` | `nhs-trud` | `nhs-ods` | `nhs-epd` | `nhs-cli` | `nhs-fake` | canonical |
| en-001 | English (World) | done | `nhs-dmd` | `dmd-research-notes` | `nhs-trud` | `nhs-ods` | `nhs-epd` | `nhs-cli` | `nhs-fake` | en-us, British spelling |
| en-gb | English (UK) | done | `nhs-dmd` | `dmd-research-notes` | `nhs-trud` | `nhs-ods` | `nhs-epd` | `nhs-cli` | `nhs-fake` | en-us, British spelling |
| zh-cn | 中文 (中国) | done | `nhs-药品与器械字典` | `dmd-研究笔记` | `nhs-trud-下载客户端` | `nhs-机构数据服务` | `nhs-英格兰处方数据集` | `nhs-命令行工具` | `nhs-虚构数据` | translation |
| zh-001 | 中文 (世界) | done | `nhs-药品与器械字典` | `dmd-研究笔记` | `nhs-trud-下载客户端` | `nhs-机构数据服务` | `nhs-英格兰处方数据集` | `nhs-命令行工具` | `nhs-虚构数据` | copy of zh-cn |
| hi-in | हिन्दी (भारत) | done | `nhs-औषधि-और-उपकरण-शब्दकोश` | `dmd-शोध-टिप्पणियाँ` | `nhs-trud-डाउनलोड-क्लाइंट` | `nhs-संगठन-डेटा-सेवा` | `nhs-इंग्लैंड-प्रिस्क्रिप्शन-डेटासेट` | `nhs-कमांड-लाइन` | `nhs-काल्पनिक-डेटा` | translation |
| hi-001 | हिन्दी (विश्व) | done | `nhs-औषधि-और-उपकरण-शब्दकोश` | `dmd-शोध-टिप्पणियाँ` | `nhs-trud-डाउनलोड-क्लाइंट` | `nhs-संगठन-डेटा-सेवा` | `nhs-इंग्लैंड-प्रिस्क्रिप्शन-डेटासेट` | `nhs-कमांड-लाइन` | `nhs-काल्पनिक-डेटा` | copy of hi-in |
| cy-gb | Cymraeg (DU) | done | `nhs-geiriadur-meddyginiaethau-a-dyfeisiau` | `nodiadau-ymchwil-dmd` | `nhs-cleient-trud` | `nhs-gwasanaeth-data-sefydliadau` | `nhs-set-ddata-rhagnodi-lloegr` | `nhs-llinell-orchymyn` | `nhs-data-ffug` | translation |
| cy-001 | Cymraeg (Byd) | done | `nhs-geiriadur-meddyginiaethau-a-dyfeisiau` | `nodiadau-ymchwil-dmd` | `nhs-cleient-trud` | `nhs-gwasanaeth-data-sefydliadau` | `nhs-set-ddata-rhagnodi-lloegr` | `nhs-llinell-orchymyn` | `nhs-data-ffug` | copy of cy-gb |
| ar-eg | العربية (مصر) | done | `nhs-قاموس-الأدوية-والأجهزة` | `ملاحظات-بحث-dmd` | `nhs-عميل-trud` | `nhs-خدمة-بيانات-المؤسسات` | `nhs-مجموعة-بيانات-الوصفات-في-إنجلترا` | `nhs-سطر-الأوامر` | `nhs-بيانات-وهمية` | translation (Modern Standard Arabic) |
| ar-001 | العربية (العالم) | done | `nhs-قاموس-الأدوية-والأجهزة` | `ملاحظات-بحث-dmd` | `nhs-عميل-trud` | `nhs-خدمة-بيانات-المؤسسات` | `nhs-مجموعة-بيانات-الوصفات-في-إنجلترا` | `nhs-سطر-الأوامر` | `nhs-بيانات-وهمية` | copy of ar-eg |

Each home page has three paragraphs between its title and first section. They supply the subheadline, introduction and translation links, in that order. The ODS topic and home page cover GP practices, NHS trusts, Sub-ICB locations, NHS England regions, primary care networks, Welsh local health boards, trust and board sites, and the optional ORD XML and FHIR R4 JSON readers for Scottish organisations and ICB roles.

The TRUD topics cover both download verification and offline dm+d parsing with the `download_dmd` example.

Peer ids:

- Home: `bcfa0d10f587e17918e63d66035e7e54`
- nhs-dmd: `165808d6b642948539a5aaa82a0fd660`
- dm+d research notes: `f3df8151611ba2531648e65854ed3e1e`
- nhs-trud: `8375dfafd80ae95bd13e0d336c72a38c`
- nhs-ods: `5f10b0c86fdd54bf62e1db7f0c3fbc76`
- nhs-epd: `b0556a8f764ad5231cb5ad09d23399e3`
- nhs-cli: `d9edceca4538ddcabe5aa5abc254419a`
- nhs-fake: `480c1b982bccd2750781e3ec25f651ad`

Deferred (2026-12-08): the other 35 languages in `locales.tsv`. Translate them only when asked.

Website: `nhs-rust.github.io/` renders every locale at `/locales/<code>/` and `/locales/<code>/topics/<slug>/`, with split per-locale content JSON (`src/lib/generated/locales/<code>.json`), per-locale search indexes (`/search/index.json` and `/search/<code>.json`), Schema.org JSON-LD (`src/lib/schema.ts`), labels in `src/lib/locales.ts`, UI strings in `src/lib/i18n.ts`, the Lily `PickerBar`, `/sitemap.xml`, and `/locales/<code>/sitemap.xml`. It publishes via `make publish`; see `spec/monorepo-github-pages/index.md`.
