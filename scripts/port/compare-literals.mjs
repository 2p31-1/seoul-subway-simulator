// 웹 모듈과 Rust 이식의 수·문자열·Math 호출을 나온 순서대로 맞대어 빠지거나 바뀐 곳을 찾는다.
// node scripts/port/compare-literals.mjs <web.ts> <port.rs> [--ops] [--logic] [--names] [--all] [--ignore=수,수]
//   --ops  산술 연산자와 부호도 함께 맞댄다
//   --ignore=3.2,700  기본 인자처럼 이식에만 나와도 되는 수를 감춘다
//   --logic  비교, &&, ||도 함께 맞댄다
//   --names  변수·함수 이름(소문자_밑줄로 바꿔)도 함께 맞대 뒤바뀐 인자를 찾는다
//   --all  생략된 기본 인자로 보이는 0과 1의 추가도 보인다
// 정적 대조라 순서를 바꿔 쓴 식은 차이로 나올 수 있다. 오라클 시험을 대신하지 않는다.
import fs from 'node:fs'
const args = process.argv.slice(2), flags = new Set(args.filter(a => a.startsWith('--')))
const [web, port] = args.filter(a => !a.startsWith('--'))
if (!port) { console.error('사용법: compare-literals.mjs <web.ts> <port.rs> [--ops] [--logic] [--names] [--all]'); process.exit(2) }
const names_too = flags.has('--names'), logic = flags.has('--logic'), ops = flags.has('--ops'), all = flags.has('--all')
const ignored = new Set([0, 1, ...(args.find(a => a.startsWith('--ignore='))?.slice(9).split(',').map(Number) ?? [])])
const names = 'sin cos tan asin acos atan atan2 hypot exp log log2 log10 pow sqrt cbrt abs floor ceil round trunc sign min max sinh cosh tanh imul'.split(' ')

const skip = new Set(('const let mut ref if else for of in while return new as function export private public readonly static override async await ' +
  'this self Self js Math true false null undefined None Some Ok fn pub impl struct enum type interface match move loop dyn where use mod crate super ' +
  'f64 f32 u8 u16 u32 u64 i32 i64 usize bool str String string number boolean void Vec Option Rc Ref RefCell Cell Box P P3 p T Vector3 v3 upto through iter into copied collect ' +
  'clone borrow borrow_mut to_vec vec format get unwrap with is_some is_none entries values set WHITE to_string push extend retain filter map as_ref as_deref is_some_and map_or unwrap_or unwrap_or_else unwrap_or_default default Default enumerate ' +
  'entry or_insert_with chain concat to_owned continue num Num truthy white ink st stop s self Some next_back course b c labels or for_each forEach toArray Sweep cloned').split(' '))
const alias = {includes: 'contains', has: 'contains', length: 'len', some: 'any', find_index: 'position', sort_by: 'sort', box_r: 'box', place_r: 'place', sweep_with: 'sweep', fill_text_in: 'fill_text', to_reversed: 'rev', reverse: 'rev', contains_key: 'contains'}
function tokens(source, rust) {
  const out = []
  let i = 0, line = 1
  const push = (kind, value, at = line) => {
    if (kind === 'text') {   // '#rrggbb'와 0xrrggbb, '700 12px 글꼴'과 나눠 쓴 값은 같은 것이다
      const hex = /^#([\da-f]{3}|[\da-f]{6})$/i.exec(value)
      if (hex) return out.push({kind: 'num', value: parseInt(hex[1].length === 3 ? hex[1].replace(/./g, '$&$&') : hex[1], 16), line: at})
      const weight = /^(\d{3}) (?:(\d+)px ?(.*))?$/.exec(value)
      if (weight) { for (const n of [weight[1], weight[2]]) if (n) out.push({kind: 'num', value: +n, line: at}); if (weight[3]) out.push({kind: 'text', value: weight[3], line: at}); return }
      if (value === 'px ') return
    }
    out.push({kind, value, line: at})
  }
  const word = /[A-Za-z_$\u0080-\uffff][\w$\u0080-\uffff]*/y
  const number = rust
    ? /0x[\da-fA-F_]+|\d[\d_]*(?:\.(?![.A-Za-z_])[\d_]*)?(?:[eE][+-]?\d+)?(?:_?(?:f64|f32|usize|u8|u16|u32|u64|i32|i64|isize))?/y
    : /0x[\da-fA-F_]+|(?:\d[\d_]*(?:\.[\d_]*)?|\.\d[\d_]*)(?:[eE][+-]?\d+)?/y
  const stack = []   // 템플릿 문자열 안의 중괄호
  const text = () => {   // 템플릿 본문: i는 여는 기호 다음
    let s = ''
    const at = line
    while (i < source.length) {
      const c = source[i]
      if (c === '\\') { s += source[i + 1]; i += 2; continue }
      if (c === '`') { i++; if (s) push('text', s, at); return }
      if (c === '$' && source[i + 1] === '{') { i += 2; if (s) push('text', s, at); stack.push(0); return }
      if (c === '\n') line++
      s += c; i++
    }
  }
  while (i < source.length) {
    const c = source[i], two = source.slice(i, i + 2)
    if (c === '\n') { line++; i++; continue }
    if (/\s/.test(c)) { i++; continue }
    if (two === '//') { while (i < source.length && source[i] !== '\n') i++; continue }
    if (two === '/*') { const end = source.indexOf('*/', i + 2) + 2; line += source.slice(i, end).split('\n').length - 1; i = end; continue }
    if (rust && c === '#' && (source[i + 1] === '[' || two === '#!')) {   // 속성
      let depth = 0
      for (i += source[i + 1] === '!' ? 2 : 1; i < source.length; i++) {
        if (source[i] === '[') depth++
        if (source[i] === '\n') line++
        if (source[i] === ']' && !--depth) { i++; break }
      }
      continue
    }
    if (rust) {
      const raw = /r(#*)"/y; raw.lastIndex = i
      const m = raw.exec(source)
      if (m && !/[\w]/.test(source[i - 1] ?? '')) {
        const end = source.indexOf('"' + m[1], i + m[0].length), s = source.slice(i + m[0].length, end)
        push('text', s); line += s.split('\n').length - 1; i = end + 1 + m[1].length; continue
      }
      if (c === "'") {   // 글자 또는 수명
        const m = /^'(\\u\{[\da-fA-F]+\}|\\.|[^\\'])'/u.exec(source.slice(i, i + 14))
        if (m) { push('text', m[1].startsWith('\\u') ? String.fromCodePoint(parseInt(m[1].slice(3), 16)) : m[1].replace(/^\\/, '')); i += m[0].length } else i++
        continue
      }
      if (c === '"') {
        let s = '', at = line
        for (i++; source[i] !== '"'; i++) {
          if (source[i] === '\\' && source[i + 1] === '\n') { i++; line++; while (/\s/.test(source[i + 1])) { i++; if (source[i] === '\n') line++ } continue }
          if (source[i] === '\\') { i++; s += source[i] === 'n' ? '\n' : source[i]; continue }
          if (source[i] === '\n') line++
          s += source[i]
        }
        i++
        for (const part of s.split(/\{[^{}]*\}/)) if (part) push('text', part, at)
        continue
      }
    } else {
      if (c === '`') { i++; text(); continue }
      if (stack.length && c === '{') stack[stack.length - 1]++
      if (stack.length && c === '}' && stack[stack.length - 1]-- === 0) { stack.pop(); i++; text(); continue }
      if (c === '"' || c === "'") {
        let s = ''
        for (i++; source[i] !== c; i++) { if (source[i] === '\\') { i++; s += source[i] === 'n' ? '\n' : source[i] } else s += source[i] }
        i++; if (s) push('text', s); continue
      }
      if (c === '/' && /[(,=:[!&|?;{}]\s*$/.test(source.slice(Math.max(0, i - 8), i))) {   // 정규식
        let set = false, s = ''
        for (i++; source[i] !== '/' || set; i++) { if (source[i] === '[') set = true; if (source[i] === ']') set = false; s += source[i]; if (source[i] === '\\') s += source[++i] }
        i++; while (/[a-z]/.test(source[i])) i++
        push('text', s); continue
      }
    }
    number.lastIndex = i
    const n = number.exec(source)
    if (n && (/\d/.test(c) || c === '.')) {
      const value = Number(n[0].replace(/_?(f64|f32|usize|u8|u16|u32|u64|i32|i64|isize)$/, m => n[0].startsWith('0x') && m[0] !== '_' ? m : '').replace(/_/g, ''))
      push('num', value); i += n[0].length; continue
    }
    if (!rust) {   // for(let j=a;j<=b;j+=s)는 시작, 끝, 걸음만 남긴다
      const m = /^for\s*\(let ([\w$]+)=/.exec(source.slice(i, i + 40))
      if (m) {
        const end = source.indexOf(')', source.indexOf(';', source.indexOf(';', i) + 1)), head = source.slice(i, end + 40)
        const t = new RegExp(`^for\\s*\\(let ${m[1].replace('$', '\\$')}=([^;]*);${m[1].replace('$', '\\$')}(<=|<)`).exec(head)
        if (t) {
          if (logic) push('loop', t[2])
          source = source.slice(0, i) + ' '.repeat(m[0].length - 1) + '(' + t[1] + ';' + ' '.repeat(t[0].length - m[0].length - t[1].length - 1) + source.slice(i + t[0].length).replace(new RegExp(`;${m[1].replace('$', '\\$')}(\\+\\+|\\+=)`), x => x[0] + ' '.repeat(x.length - 1))
          i += m[0].length
          continue
        }
      }
    } else if (logic) {
      const m = /^js::(upto|through)\(/.exec(source.slice(i, i + 13))
      if (m) { push('loop', m[1] === 'upto' ? '<' : '<='); i += m[0].length; continue }
      const r = /^for (\(?[\w, ]+\)?) in ([^{;]*?)(\.\.=?)/.exec(source.slice(i, i + 90))
      if (r && !r[2].includes('[')) push('loop', r[3] === '..' ? '<' : '<=')
      const each = /^for (\(?[\w, ]+\)?) in /.exec(source.slice(i, i + 60))
      if (each) { i += each[0].length; continue }
    }
    if (rust) {   // 재질 열거형은 웹의 문자열 키로 본다
      const m = /^Mat::([A-Z]\w*)/.exec(source.slice(i, i + 40))
      if (m) { push('text', m[1].replace(/([a-z\d])([A-Z])/g, '$1-$2').toLowerCase()); i += m[0].length; continue }
    }
    word.lastIndex = i
    const w = word.exec(source)
    if (w) {
      const value = w[0], before = source.slice(Math.max(0, i - 6), i)
      i += value.length
      if (rust && value === 'mod' && /^\s+tests?\s*\{/.test(source.slice(i, i + 12))) break
      if ((names.includes(value) || rust && /^(min|max)_of$/.test(value)) && /(Math\.|js::|\.)$/.test(before) && source[i] === '(') push('math', value.replace('_of', ''))
      else if (names_too && !skip.has(value)) {
        const id = value.replace(/([a-z\d])([A-Z])/g, '$1_$2').toLowerCase().replace(/^_+|_+$/g, '')
        if (id && !(!rust && /^\??\s*:\s*(number|string|boolean|Batch|Platform|Signs|Course|T\.|Surfaces|readonly|\(|\[|ProfilePoint|CanvasRendering|Ctx)/.test(source.slice(i, i + 24)) && !/\?[^,(){}:]*$/.test(source.slice(Math.max(0, i - 60), i - value.length))) && !(rust && /^\s*:\s*(&|f64|u32|usize|bool|Vec|Option|\[)/.test(source.slice(i, i + 20)))) push('id', alias[id] ?? (rust ? id.replace(/^set_(?=fill_style|stroke_style|font|line_|text_)/, '').replace(/^(fill|stroke|clip)_path$/, '$1') : id))
      }
      continue
    }
    if (logic) {
      const op = /===|!==|==|!=|<=|>=|&&|\|\||<|>/y
      op.lastIndex = i
      const m = op.exec(source)
      if (m && two !== '=>' && two !== '->' && source[i - 1] !== '=' && source[i - 1] !== '-') {
        const v = m[0].replace(/^(!|=)==$/, '$1=')
        const generic = v === '<' && (rust ? source[i + 1] !== ' ' : /^<[A-Za-z_][\w.]*(\[\])?([,|][^()<>]*)?>/.test(source.slice(i, i + 80)))
        if (generic) { i++; let depth = 1; for (; depth && i < source.length; i++) { if (source[i] === '<') depth++; if (source[i] === '>' && source[i - 1] !== '-' && source[i - 1] !== '=') depth-- } continue }
        i += m[0].length
        if (!(rust && v === '&&' && /[(,]$/.test(source.slice(0, i - 2).slice(-1))) && !(rust && v === '||' && /[(=,]\s*(move\s*)?$/.test(source.slice(Math.max(0, i - 12), i - 2))) && !(rust && v === '>' && source[i - 2] !== ' ')) push('op', v)
        continue
      }
    }
    if (ops) {
      const op = /\*\*|\+\+|--|->|=>|\/\/|[-+*/%]=?/y
      op.lastIndex = i
      const m = op.exec(source)
      if (m) {
        const v = m[0], operand = /[\w$)\]}."'`?]\s*$/.test(source.slice(Math.max(0, i - 24), i)) && !/\b(return|in|if|else|match|move)\s*$/.test(source.slice(Math.max(0, i - 24), i))
        i += v.length
        if (v === '**') push('math', 'pow')
        else if (['++', '--', '->', '=>', '//'].includes(v) || v === '*' && !operand) continue
        else push('op', v === '-' && !operand ? '음수' : v)
        continue
      }
    }
    i++
  }
  return out
}
const read = (path, rust) => tokens(fs.readFileSync(path, 'utf8').replace(/^\s*(import|use|pub use|export \*)[\s\S]*?(?:;|from\s*'[^']*')/gm, m => m.replace(/[^\n]/g, ' ')), rust)
const a = read(web, false), b = read(port, true)
const key = t => t.kind + ':' + t.value
const A = a.map(key), B = b.map(key)
// 최장 공통 부분열
const w = B.length + 1, table = new Uint16Array((A.length + 1) * w)
for (let i = A.length - 1; i >= 0; i--) for (let j = B.length - 1; j >= 0; j--) table[i * w + j] = A[i] === B[j] ? table[(i + 1) * w + j + 1] + 1 : Math.max(table[(i + 1) * w + j], table[i * w + j + 1])
let i = 0, j = 0, same = 0, count = 0
let gone = [], added = []
const show = t => t.kind === 'text' ? JSON.stringify(t.value) : t.kind === 'num' && Number.isInteger(t.value) && t.value > 4096 ? '0x' + t.value.toString(16) : String(t.value)
const flush = () => {
  const extra = added.filter(t => all || !(t.kind === 'num' && ignored.has(t.value)))
  const lost = gone.filter(t => all || !(t.kind === 'num' && (t.value === 0 || t.value === 1) && !extra.length))
  if (lost.length || extra.length) {
    count++
    console.log(`웹 ${gone[0]?.line ?? a[Math.min(i, a.length - 1)]?.line} / 이식 ${added[0]?.line ?? b[Math.min(j, b.length - 1)]?.line}\n  - ${lost.map(show).join(' ')}\n  + ${extra.map(show).join(' ')}`)
  }
  gone = []; added = []
}
while (i < A.length || j < B.length) {
  if (i < A.length && j < B.length && A[i] === B[j]) { flush(); same++; i++; j++ }
  else if (j >= B.length || i < A.length && table[(i + 1) * w + j] >= table[i * w + j + 1]) gone.push(a[i++])
  else added.push(b[j++])
}
flush()
console.log(`일치 ${same} / 웹 ${A.length} / 이식 ${B.length}, 차이 묶음 ${count}`)
