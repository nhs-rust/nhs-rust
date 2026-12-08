// UI chrome strings, per language. Page content comes from locales/<code>/ markdown;
// these are the words around it: navigation, pickers, breadcrumbs, pagination, footer.

import { languageOf } from './locales.js';

export type UI = {
	skipToContent: string;
	brandTagline: string;
	nav: { label: string; home: string; crates: string; locales: string; github: string };
	pickers: {
		theme: string;
		locale: string;
		textSize: string;
		share: string;
		copyLink: string;
		linkCopied: string;
		copyFailed: string;
		themes: Record<'light' | 'dark', string>;
		sizes: Record<'largest' | 'larger' | 'large' | 'normal' | 'small' | 'smaller' | 'smallest', string>;
	};
	translations: string;
	breadcrumb: string;
	topics: string;
	topicPosition: (n: number, total: number) => string;
	pagination: string;
	previous: string;
	next: string;
	sitemap: string;
	footer: { label: string; codeLicensed: string; builtWith: string; and: string; designSystem: string; disclaimer: string };
};

const en: UI = {
	skipToContent: 'Skip to content',
	brandTagline: 'UK NHS crates for Rust',
	nav: { label: 'Primary', home: 'Home', crates: 'Crates', locales: 'Languages', github: 'GitHub' },
	pickers: {
		theme: 'Color theme',
		locale: 'Language',
		textSize: 'Text size',
		share: 'Share this page',
		copyLink: 'Copy link',
		linkCopied: 'Link copied',
		copyFailed: "Couldn't copy link",
		themes: { light: 'Light', dark: 'Dark' },
		sizes: { largest: 'Largest', larger: 'Larger', large: 'Large', normal: 'Normal', small: 'Small', smaller: 'Smaller', smallest: 'Smallest' }
	},
	translations: 'Translations:',
	breadcrumb: 'Breadcrumb',
	topics: 'Topics',
	topicPosition: (n, total) => `Topic ${n} of ${total}`,
	pagination: 'Topic pages',
	previous: 'Previous',
	next: 'Next',
	sitemap: 'Site map',
	footer: {
		label: 'Site footer',
		codeLicensed: 'Code licensed',
		builtWith: 'Built with',
		and: 'and the',
		designSystem: 'Lily Design System',
		disclaimer:
			'This is an independent open source project. It is not affiliated with or endorsed by the NHS, NHS England, or NHSBSA, and it ships no dm+d data.'
	}
};

const enGb: UI = { ...en, pickers: { ...en.pickers, theme: 'Colour theme' } };

const zh: UI = {
	skipToContent: '跳到正文',
	brandTagline: '面向 Rust 的英国 NHS crate',
	nav: { label: '主导航', home: '首页', crates: 'Crate', locales: '语言', github: 'GitHub' },
	pickers: {
		theme: '颜色主题',
		locale: '语言',
		textSize: '文字大小',
		share: '分享此页面',
		copyLink: '复制链接',
		linkCopied: '链接已复制',
		copyFailed: '无法复制链接',
		themes: { light: '浅色', dark: '深色' },
		sizes: { largest: '最大', larger: '更大', large: '大', normal: '正常', small: '小', smaller: '更小', smallest: '最小' }
	},
	translations: '翻译：',
	breadcrumb: '导航路径',
	topics: '主题',
	topicPosition: (n, total) => `第 ${n} 个主题，共 ${total} 个`,
	pagination: '主题页面',
	previous: '上一页',
	next: '下一页',
	sitemap: '网站地图',
	footer: {
		label: '网站页脚',
		codeLicensed: '代码许可证',
		builtWith: '使用',
		and: '和',
		designSystem: 'Lily Design System 构建',
		disclaimer: '这是一个独立的开源项目，与 NHS、NHS England 或 NHSBSA 无关，也未获得其认可，并且不包含任何 dm+d 数据。'
	}
};

const hi: UI = {
	skipToContent: 'सामग्री पर जाएँ',
	brandTagline: 'Rust के लिए UK NHS crates',
	nav: { label: 'मुख्य', home: 'मुखपृष्ठ', crates: 'Crates', locales: 'भाषाएँ', github: 'GitHub' },
	pickers: {
		theme: 'रंग थीम',
		locale: 'भाषा',
		textSize: 'पाठ का आकार',
		share: 'यह पेज साझा करें',
		copyLink: 'लिंक कॉपी करें',
		linkCopied: 'लिंक कॉपी हो गया',
		copyFailed: 'लिंक कॉपी नहीं हो सका',
		themes: { light: 'हल्की', dark: 'गहरी' },
		sizes: { largest: 'सबसे बड़ा', larger: 'और बड़ा', large: 'बड़ा', normal: 'सामान्य', small: 'छोटा', smaller: 'और छोटा', smallest: 'सबसे छोटा' }
	},
	translations: 'अनुवाद:',
	breadcrumb: 'ब्रेडक्रंब',
	topics: 'विषय',
	topicPosition: (n, total) => `विषय ${n}, कुल ${total} में से`,
	pagination: 'विषय पेज',
	previous: 'पिछला',
	next: 'अगला',
	sitemap: 'साइट मैप',
	footer: {
		label: 'साइट फ़ुटर',
		codeLicensed: 'कोड लाइसेंस',
		builtWith: 'निर्माण में प्रयुक्त:',
		and: 'और',
		designSystem: 'Lily Design System',
		disclaimer:
			'यह एक स्वतंत्र ओपन सोर्स परियोजना है। यह NHS, NHS England या NHSBSA से संबद्ध नहीं है, न ही उनके द्वारा समर्थित है, और इसमें कोई dm+d डेटा शामिल नहीं है।'
	}
};

const cy: UI = {
	skipToContent: "Neidio i'r cynnwys",
	brandTagline: 'Crates GIG y DU ar gyfer Rust',
	nav: { label: 'Prif', home: 'Hafan', crates: 'Crates', locales: 'Ieithoedd', github: 'GitHub' },
	pickers: {
		theme: 'Thema lliw',
		locale: 'Iaith',
		textSize: 'Maint testun',
		share: "Rhannu'r dudalen hon",
		copyLink: 'Copïo dolen',
		linkCopied: 'Dolen wedi’i chopïo',
		copyFailed: "Methu copïo'r ddolen",
		themes: { light: 'Golau', dark: 'Tywyll' },
		sizes: { largest: 'Mwyaf', larger: 'Mwy', large: 'Mawr', normal: 'Arferol', small: 'Bach', smaller: 'Llai', smallest: 'Lleiaf' }
	},
	translations: 'Cyfieithiadau:',
	breadcrumb: 'Briwsion bara',
	topics: 'Pynciau',
	topicPosition: (n, total) => `Pwnc ${n} o ${total}`,
	pagination: 'Tudalennau pwnc',
	previous: 'Blaenorol',
	next: 'Nesaf',
	sitemap: 'Map o’r wefan',
	footer: {
		label: 'Troedyn y wefan',
		codeLicensed: 'Trwydded y cod',
		builtWith: 'Adeiladwyd gyda',
		and: "a'r",
		designSystem: 'Lily Design System',
		disclaimer:
			"Prosiect ffynhonnell agored annibynnol yw hwn. Nid yw'n gysylltiedig â'r GIG, NHS England nac NHSBSA nac wedi'i gymeradwyo ganddynt, ac nid yw'n cynnwys unrhyw ddata dm+d."
	}
};

const ar: UI = {
	skipToContent: 'تخطَّ إلى المحتوى',
	brandTagline: 'حزم NHS البريطانية بلغة Rust',
	nav: { label: 'التنقل الرئيسي', home: 'الرئيسية', crates: 'الحزم', locales: 'اللغات', github: 'GitHub' },
	pickers: {
		theme: 'سمة الألوان',
		locale: 'اللغة',
		textSize: 'حجم النص',
		share: 'شارك هذه الصفحة',
		copyLink: 'نسخ الرابط',
		linkCopied: 'تم نسخ الرابط',
		copyFailed: 'تعذّر نسخ الرابط',
		themes: { light: 'فاتحة', dark: 'داكنة' },
		sizes: { largest: 'الأكبر', larger: 'أكبر', large: 'كبير', normal: 'عادي', small: 'صغير', smaller: 'أصغر', smallest: 'الأصغر' }
	},
	translations: 'الترجمات:',
	breadcrumb: 'مسار التنقل',
	topics: 'الموضوعات',
	topicPosition: (n, total) => `الموضوع ${n} من ${total}`,
	pagination: 'صفحات الموضوعات',
	previous: 'السابق',
	next: 'التالي',
	sitemap: 'خريطة الموقع',
	footer: {
		label: 'تذييل الموقع',
		codeLicensed: 'ترخيص الشيفرة',
		builtWith: 'بُني باستخدام',
		and: 'و',
		designSystem: 'Lily Design System',
		disclaimer:
			'هذا مشروع مستقل مفتوح المصدر. لا يتبع NHS أو NHS England أو NHSBSA ولا يحظى بتأييدها، ولا يتضمن أي بيانات من dm+d.'
	}
};

const BY_LANGUAGE: Record<string, UI> = { en, zh, hi, cy, ar };

/** UI strings for a locale code, falling back to US English. */
export function ui(locale: string | null | undefined): UI {
	if (!locale) return en;
	if (locale === 'en-gb' || locale === 'en-001') return enGb;
	return BY_LANGUAGE[languageOf(locale)] ?? en;
}
