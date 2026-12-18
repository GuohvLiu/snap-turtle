import zhCN from "./locales/zh-CN.json";
import enUS from "./locales/en-US.json";

type Dict = typeof zhCN;

const dicts: Record<"zh" | "en", Dict> = { zh: zhCN, en: enUS };

const tag = navigator.language.toLowerCase();
const lang: "zh" | "en" = tag.startsWith("zh") ? "zh" : "en";

export const strings: Dict = dicts[lang];
export const locale: "zh" | "en" = lang;