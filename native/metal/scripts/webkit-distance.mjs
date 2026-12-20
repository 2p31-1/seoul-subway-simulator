// How far lines of text stand apart in two folders of start-reference.mjs,
// one from Chromium and one from WebKit, in points. The native screens have
// the places of the first one.
//   node scripts/webkit-distance.mjs CHROMIUM WEBKIT
import {existsSync,readdirSync,readFileSync} from 'node:fs'
import {join} from 'node:path'

const [chromium,webkit]=process.argv.slice(2)
// Only what is in sight: not what lies outside the window or is scrolled out of
// its list, where small differences of many rows add up.
function texts(file){
  const {boxes,size:[,height]}=JSON.parse(readFileSync(file,'utf8')),out=[],lists=[]
  for(const {n,d,b} of boxes){
    while(lists.length&&d<=lists.at(-1).d)lists.pop()
    if(/s-results|dialog|^aside/.test(n))lists.push({d,b})
    const seen=[{b:[0,0,0,height]},...lists].every(l=>b[1]+b[3]>l.b[1]&&b[1]<l.b[1]+l.b[3])
    if(n.startsWith('"')&&b[3]>0&&seen)out.push({n,b})
  }
  return out
}
const apart=[]
let lone=0,screens=0
for(const size of readdirSync(webkit).filter(d=>!d.includes('.')))for(const name of readdirSync(join(webkit,size))){
  const other=join(chromium,size,name)
  if(!name.endsWith('.json')||!existsSync(other))continue
  screens++
  const left=texts(other)
  for(const {n,b} of texts(join(webkit,size,name))){
    // A text of several lines has one box: its first line counts.
    const same=left.filter(e=>e.n===n).sort((p,q)=>Math.hypot(p.b[0]-b[0],p.b[1]-b[1])-Math.hypot(q.b[0]-b[0],q.b[1]-b[1]))[0]
    if(!same){lone++;continue}
    left.splice(left.indexOf(same),1)
    const wraps=same.b[3]>30||b[3]>30,tall=wraps?null:b[3]
    // WebKit does not round the ascent of Inter, Chromium does.
    const size_=tall&&tall/1.21
    const down=tall?b[1]+.96875*size_-(same.b[1]+Math.round(.96875*size_)):b[1]-same.b[1]
    apart.push({at:`${size}/${name.slice(0,-5)} ${n}`,x:b[0]-same.b[0],y:down,wraps,tall:b[3]-same.b[3]})
  }
}
const share=(k,v)=>(100*apart.filter(a=>Math.abs(a[k])<=v).length/apart.length).toFixed(1)+'%'
for(const [k,way] of [['x','가로'],['y','세로']]){
  console.log(`${way}: 글 ${apart.length}개, 1/2pt 안 ${share(k,.5)}, 1pt 안 ${share(k,1)}, 2pt 안 ${share(k,2)}`)
  const seen=new Set()
  for(const a of apart.toSorted((p,q)=>Math.abs(q[k])-Math.abs(p[k]))){
    const key=a.at.split(' ')[0]
    if(seen.has(key))continue
    seen.add(key)
    console.log('  '+a[k].toFixed(2).padStart(6),a.at)
    if(seen.size>=16)break
  }
}
console.log(`${screens}개 화면, 짝이 없는 글 ${lone}개`)
