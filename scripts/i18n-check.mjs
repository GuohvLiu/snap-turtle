// 语言文件对账，同时看住源码里有没有漏出去的中文
// pnpm check:i18n

import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const root = new URL("..", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1");
const desktop = join(root, "apps", "desktop");
const locales = join(desktop, "src", "locales");

function flatten(value, prefix = "") {
  const out = {};
  for (const [key, child] of Object.entries(value)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (child && typeof child === "object") Object.assign(out, flatten(child, path));
    else out[path] = child;
  }
  return out;
}

function readLocale(name) {
  return flatten(JSON.parse(readFileSync(join(locales, `${name}.json`), "utf8")));
}

const zh = readLocale("zh-CN");
const en = readLocale("en-US");
const problems = [];

for (const key of Object.keys(zh)) if (!(key in en)) problems.push(`en-US 缺 ${key}`);
for (const key of Object.keys(en)) if (!(key in zh)) problems.push(`zh-CN 缺 ${key}`);

function walk(dir, exts, skip) {
  const files = [];
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry);
    if (skip.some((s) => full.includes(s))) continue;
    if (statSync(full).isDirectory()) files.push(...walk(full, exts, skip));
    else if (exts.some((e) => full.endsWith(e))) files.push(full);
  }
  return files;
}

function stripComments(text) {
  return text
    .replace(/<!--[\s\S]*?-->/g, "")
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/^\s*\/\/.*$/gm, "");
}

const sources = [
  ...walk(join(desktop, "src"), [".ts", ".vue"], [locales]),
  ...walk(join(desktop, "src-tauri", "src"), [".rs"], []),
];

for (const file of sources) {
  const lines = stripComments(readFileSync(file, "utf8")).split("\n");
  lines.forEach((line, index) => {
    if (/[\u4e00-\u9fff]/.test(line)) {
      problems.push(`${relative(root, file)}:${index + 1} 有中文没走语言文件`);
    }
  });
}

if (problems.length) {
  console.error(problems.join("\n"));
  process.exit(1);
}

console.log(`语言文件 ${Object.keys(zh).length} 条，两侧对齐，源码没有散落的中文`);