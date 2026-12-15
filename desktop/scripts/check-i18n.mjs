// 界面多语言检查（src/renderer，见 common/i18n.js）：
// 1. 代码里 t('中文') / tc('语境', '中文') 用到的 key、HTML 里写死的中文（文本、title、placeholder、aria-label）都要在英文词典里；
// 2. 列出没有包进 t() 的中文字符串（注释、console.*、带 // i18n-ignore 的行、/* i18n-ignore-start */…/* i18n-ignore-end */ 之间不算）。
// 用法：node desktop/scripts/check-i18n.mjs [--list]（--list：打印每一处未翻译 / 缺词条的位置）
// 有缺词条或未包 t() 的中文时退出码 1。
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const SRC = path.join(ROOT, 'src', 'renderer');
const PAGES = ['app', 'viewer', 'overlay', 'common'];
const SKIP = new Set(['common/i18n.js', 'app/p2a-feedback.js']);
const CJK = /[㐀-鿿]/;
const LIST = process.argv.includes('--list');

function walk(dir) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) out.push(...walk(p));
    else out.push(p);
  }
  return out;
}

const files = PAGES.flatMap((d) => walk(path.join(SRC, d))).map((p) => path.relative(SRC, p).split(path.sep).join('/'));

// 英文词典：执行 common/locales/en-*.js
const sandbox = { window: {} };
vm.createContext(sandbox);
for (const f of files.filter((f) => /^common\/locales\/en-.*\.js$/.test(f))) {
  vm.runInContext(fs.readFileSync(path.join(SRC, f), 'utf8'), sandbox, { filename: f });
}
const EN = (sandbox.window.__PPDESK_LOCALES__ || {}).en || {};

/** 简易 JS 词法：返回字符串字面量（含模板串）及其位置，跳过注释和正则 */
function literals(src) {
  const out = [];
  let i = 0;
  let line = 1;
  let ignore = false;
  let prevSig = '';
  const lineIgnored = new Set();
  src.split('\n').forEach((l, idx) => { if (/i18n-ignore(?!-)/.test(l) || /\bconsole\.\w+\(/.test(l)) lineIgnored.add(idx + 1); });
  while (i < src.length) {
    const c = src[i];
    if (c === '\n') { line++; i++; continue; }
    if (c === '/' && src[i + 1] === '/') { while (i < src.length && src[i] !== '\n') i++; continue; }
    if (c === '/' && src[i + 1] === '*') {
      const end = src.indexOf('*/', i + 2);
      const body = src.slice(i, end + 2);
      if (/i18n-ignore-start/.test(body)) ignore = true;
      if (/i18n-ignore-end/.test(body)) ignore = false;
      line += (body.match(/\n/g) || []).length;
      i = end + 2;
      continue;
    }
    if (c === '/' && /[(,=:[!&|?{};+\-*%<>~^]$|^$|return$|typeof$/.test(prevSig)) {
      // 正则字面量
      i++;
      let cls = false;
      while (i < src.length) {
        if (src[i] === '\\') { i += 2; continue; }
        if (src[i] === '[') cls = true;
        else if (src[i] === ']') cls = false;
        else if (src[i] === '/' && !cls) break;
        else if (src[i] === '\n') break;
        i++;
      }
      i++;
      prevSig = 'x';
      continue;
    }
    if (c === "'" || c === '"' || c === '`') {
      const start = i;
      const startLine = line;
      let text = '';
      let hasExpr = false;
      i++;
      while (i < src.length && src[i] !== c) {
        if (src[i] === '\\') { text += src[i] + src[i + 1]; i += 2; continue; }
        if (c === '`' && src[i] === '$' && src[i + 1] === '{') {
          // ${…} 里的表达式单独解析（其中的 t('中文') 算已翻译），模板本身的文字只记一个占位
          hasExpr = true;
          let depth = 1;
          const exprStart = i + 2;
          i += 2;
          while (i < src.length && depth > 0) {
            if (src[i] === '{') depth++;
            else if (src[i] === '}') depth--;
            if (depth > 0) i++;
          }
          const expr = src.slice(exprStart, i);
          const pad = src.slice(0, exprStart).replace(/[^\n]/g, ' ');
          for (const inner of literals(pad + expr)) out.push({ ...inner, ignored: inner.ignored || ignore || lineIgnored.has(inner.line), src: pad + expr });
          line += (expr.match(/\n/g) || []).length;
          i++;
          text += '${…}';
          continue;
        }
        if (src[i] === '\n') line++;
        text += src[i];
        i++;
      }
      i++;
      out.push({ start, line: startLine, text, hasExpr, quote: c, ignored: ignore || lineIgnored.has(startLine) });
      prevSig = 'x';
      continue;
    }
    if (!/\s/.test(c)) {
      // 记录上一个有意义的记号（判断 / 是不是正则）
      if (/[A-Za-z0-9_$]/.test(c)) {
        let j = i;
        while (j < src.length && /[A-Za-z0-9_$]/.test(src[j])) j++;
        prevSig = src.slice(i, j);
        i = j;
        continue;
      }
      prevSig = c;
    }
    i++;
  }
  return out;
}

function unescape(s, q) {
  try { return q === '`' ? s.replace(/\\`/g, '`').replace(/\\n/g, '\n') : JSON.parse('"' + s.replace(/\\'/g, "'").replace(/"/g, '\\"') + '"'); }
  catch { return s; }
}

const missing = [];
const unwrapped = [];
const used = new Set();

for (const f of files) {
  if (SKIP.has(f) || f.startsWith('common/locales/')) continue;
  const full = path.join(SRC, f);
  const src = fs.readFileSync(full, 'utf8');
  if (f.endsWith('.js')) {
    for (const lit of literals(src)) {
      const base = lit.src || src;
      const before = base.slice(Math.max(0, lit.start - 80), lit.start);
      const isT = /\bt\(\s*$/.test(before);
      const ctx = /\btc\(\s*(['"])([^'"]+)\1\s*,\s*$/.exec(before);
      if (!CJK.test(lit.text) && !((isT || ctx) && /[^\x00-\x7f]/.test(lit.text))) continue;
      if (isT || ctx) {
        const key = (ctx ? ctx[2] + '::' : '') + unescape(lit.text, lit.quote);
        used.add(key);
        if (lit.hasExpr) unwrapped.push(`${f}:${lit.line} t() 里不能用 \${}，请改成 {占位符}：${lit.text.slice(0, 60)}`);
        else if (!(key in EN)) missing.push(`${f}:${lit.line} ${key}`);
      } else if (!lit.ignored) {
        unwrapped.push(`${f}:${lit.line} ${lit.text.replace(/\s+/g, ' ').slice(0, 80)}`);
      }
    }
  } else if (f.endsWith('.html')) {
    const body = src.replace(/<!--[\s\S]*?-->/g, (m) => m.replace(/[^\n]/g, ' ')).replace(/<(script|style)[\s\S]*?<\/\1>/g, (m) => m.replace(/[^\n]/g, ' '));
    const lineOf = (idx) => body.slice(0, idx).split('\n').length;
    for (const m of body.matchAll(/>([^<>]+)</g)) {
      const t = m[1].trim();
      if (t && CJK.test(t)) { used.add(t); if (!(t in EN)) missing.push(`${f}:${lineOf(m.index)} ${t}`); }
    }
    for (const m of body.matchAll(/\s(title|placeholder|aria-label)="([^"]*)"/g)) {
      const t = m[2];
      if (CJK.test(t)) { used.add(t); if (!(t in EN)) missing.push(`${f}:${lineOf(m.index)} ${t}`); }
    }
  }
}

const unused = Object.keys(EN).filter((k) => !used.has(k) && !k.startsWith('peer::') && !k.startsWith('dyn::'));
console.log(`英文词条 ${Object.keys(EN).length} 条；用到 ${used.size} 个 key；缺英文 ${missing.length}；未包 t() 的中文 ${unwrapped.length}；词典里没用到 ${unused.length}`);
if (LIST || missing.length + unwrapped.length <= 40) {
  if (missing.length) console.log('\n缺英文：\n  ' + missing.join('\n  '));
  if (unwrapped.length) console.log('\n未包 t() 的中文：\n  ' + unwrapped.join('\n  '));
}
if (LIST && unused.length) console.log('\n词典里没用到：\n  ' + unused.join('\n  '));
process.exit(missing.length + unwrapped.length ? 1 : 0);
