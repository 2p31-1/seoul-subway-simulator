// macOS `sample` 결과에서 주 스레드의 함수별 포함 시간 비율을 뽑는다.
// node scripts/perf/sample-tree.mjs 파일 [최소 비율 %]
import {readFileSync} from 'node:fs'
const [file,floor='2']=process.argv.slice(2)
const lines=readFileSync(file,'utf8').split('\n'),from=lines.findIndex(l=>l.startsWith('Call graph'))
/** Rust v0 맹글링에서 식별자만 잇는다. */
const plain=s=>{
  if(!s.startsWith('_R'))return s.replace(/\(.*$/,'').slice(0,90)
  const out=[]
  for(let i=2;i<s.length;){
    const m=/^\d+/.exec(s.slice(i))
    if(!m||s[i]==='0'){i++;continue}
    const n=+m[0];let at=i+m[0].length;if(s[at]==='_')at++
    const word=s.slice(at,at+n)
    if(word.length===n&&/^[A-Za-z_]\w*$/.test(word)){out.push(word);i=at+n}else i++
  }
  return out.slice(0,6).join('::')
}
const stack=[],total=new Map(),self=new Map();let sum=0,threads=0
for(const line of lines.slice(from+1)){
  const m=/^(\s*[+!:| ]*)(\d+) (.+?)(?:\s+\(in (.+?)\).*)?$/.exec(line)
  if(!m)continue
  const depth=m[1].length,n=+m[2],name=m[3]
  if(/^Thread_/.test(name)){if(++threads>1)break;sum=n;stack.length=0;continue}
  while(stack.length&&stack.at(-1).depth>=depth)stack.pop()
  const key=plain(name)+(m[4]&&!name.startsWith('_R')?` [${m[4]}]`:'')
  if(!stack.some(s=>s.key===key))total.set(key,(total.get(key)??0)+n)
  self.set(key,(self.get(key)??0)+n)
  const up=stack.at(-1);if(up)self.set(up.key,self.get(up.key)-n)
  stack.push({depth,key})
}
console.log(`주 스레드 표본 ${sum}`)
for(const [k,n] of [...total].sort((a,b)=>b[1]-a[1]))if(100*n/sum>=+floor)
  console.log(`${(100*n/sum).toFixed(1).padStart(5)}%  자신 ${(100*self.get(k)/sum).toFixed(1).padStart(4)}%  ${k}`)
