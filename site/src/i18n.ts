export type Locale = 'es' | 'en';
export type Translate = (spanish: string, english: string) => string;

const base = import.meta.env.BASE_URL;

const englishGuideSlugs: Record<string, string> = {
  rendimiento: 'benchmarks',
  'rendimiento-alpha2': 'alpha2-benchmarks',
  'rendimiento-linux': 'linux-benchmarks',
  'perfil-linux': 'linux-profiling',
  'factura-linux': 'linux-invoice',
};

export const otherLocale = (locale: Locale): Locale => locale === 'es' ? 'en' : 'es';
export const homePath = (locale: Locale) => locale === 'en' ? base : `${base}es/`;
export const guideSlug = (locale: Locale, id: string) => locale === 'en' ? (englishGuideSlugs[id] ?? id) : id;
export const guidePath = (locale: Locale, id: string) => `${homePath(locale)}docs/${guideSlug(locale, id)}/`;
export const textFor = (locale: Locale): Translate => (spanish, english) => locale === 'en' ? english : spanish;

export const sharedCopy = {
  es: {
    skip: 'Ir al contenido', navigation: 'Navegación principal', docs: 'Documentación',
    resources: 'Recursos del proyecto', license: 'Licencia MIT', guides: 'Guías de KrabPdf',
    alternateLanguage: 'English',
  },
  en: {
    skip: 'Skip to content', navigation: 'Main navigation', docs: 'Documentation',
    resources: 'Project resources', license: 'MIT license', guides: 'KrabPdf guides',
    alternateLanguage: 'Español',
  },
} as const;
