// for(;;i++)를 while로 옮기면서 continue가 증감을 건너뛰는 곳을 찾는다. 끝나지 않는 반복이 된다.
// node scripts/port/find-skipped-steps.mjs <port.rs>...
import fs from 'node:fs'
let found = 0
for (const file of process.argv.slice(2)) {
  const text = fs.readFileSync(file, 'utf8').replace(/\/\/[^\n]*/g, m => ' '.repeat(m.length)).replace(/"(?:\\.|[^"\\])*"/gs, m => m.replace(/[^\n]/g, '_'))
  const line = i => text.slice(0, i).split('\n').length
  const close = open => { let depth = 0; for (let i = open; i < text.length; i++) { if (text[i] === '{') depth++; if (text[i] === '}' && !--depth) return i } return text.length }
  for (const m of text.matchAll(/(?<![\w'])(?:'\w+\s*:\s*)?while\s+(?!let\b)([^{;]+)\{/g)) {
    const open = m.index + m[0].length - 1, end = close(open)
    // 안쪽 반복의 continue는 이 반복의 것이 아니다
    let body = text.slice(open, end)
    for (const inner of [...body.slice(1).matchAll(/(?<![\w'])(for|while|loop)\b[^{;]*\{/g)]) {
      const a = open + 1 + inner.index + inner[0].length - 1, b = close(a)
      body = body.slice(0, a - open) + body.slice(a - open, b - open).replace(/[^\n]/g, ' ') + body.slice(b - open)
    }
    for (const step of [...body.matchAll(/\b(\w+)\s*\+=/g)]) {
      if (!new RegExp(`\\b${step[1]}\\b`).test(m[1])) continue
      const skips = [...body.matchAll(/\bcontinue\b/g)].filter(c => c.index < step.index && !new RegExp(`\\b${step[1]}\\s*\\+=[^;]*;[^{}]*$`).test(body.slice(0, c.index)))
      if (skips.length) { found++; console.log(`${file}:${line(m.index)} ${step[1]}의 증감(${line(open + step.index)}행)을 건너뛰는 continue: ${skips.map(c => line(open + c.index) + '행').join(', ')}`) }
    }
  }
}
process.exit(found ? 1 : 0)
