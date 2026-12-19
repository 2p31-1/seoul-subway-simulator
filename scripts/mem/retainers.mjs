// V8 힙 스냅숏에서 뿌리부터 객체까지 가장 짧은 길을 찾는다. 파일이 커서 숫자 배열은 직접 읽는다.
// node scripts/mem/retainers.mjs <파일.heapsnapshot> <클래스 이름...>
import fs from 'node:fs'
import {fileURLToPath} from 'node:url'

export function retainers(file,classes){
  const data=fs.readFileSync(file)
  const numbers=name=>{
    let at=data.indexOf(`"${name}":[`)+name.length+4
    const out=[];let parts=[],n=0,digit=false,chunk=new Uint32Array(1<<24)
    for(;;at++){
      const c=data[at]
      if(c>=48&&c<=57){n=n*10+c-48;digit=true;continue}
      if(digit){
        out.length||(parts.length||(parts=[chunk]))
        if(numbers.k===chunk.length){chunk=new Uint32Array(1<<24);parts.push(chunk);numbers.k=0}
        chunk[numbers.k++]=n;n=0;digit=false
      }
      if(c===93)break
    }
    const all=new Uint32Array((parts.length-1)*(1<<24)+numbers.k)
    parts.forEach((p,i)=>all.set(i===parts.length-1?p.subarray(0,numbers.k):p,i*(1<<24)))
    numbers.k=0
    return all
  }
  numbers.k=0
  const metaAt=data.indexOf('"meta":')+7,metaEnd=data.indexOf('},\n',metaAt)
  let text=data.toString('utf8',metaAt,Math.max(metaEnd,metaAt+20000))
  // meta 객체의 끝을 괄호로 찾는다.
  let depth=0,end=0
  for(let i=0;i<text.length;i++){if(text[i]==='{')depth++;if(text[i]==='}'&&!--depth){end=i+1;break}}
  const meta=JSON.parse(text.slice(0,end))
  const nodes=numbers('nodes'),edges=numbers('edges')
  const stringsAt=data.lastIndexOf('"strings":[')+10
  const strings=JSON.parse(data.toString('utf8',stringsAt,data.lastIndexOf(']')+1))
  const nf=meta.node_fields,ef=meta.edge_fields,N=nf.length,E=ef.length
  const [ntype,nname,ncount]=['type','name','edge_count'].map(k=>nf.indexOf(k))
  const [etype,ename,eto]=['type','name_or_index','to_node'].map(k=>ef.indexOf(k))
  const types=meta.node_types[ntype],kinds=meta.edge_types[etype],weak=kinds.indexOf('weak')
  const total=nodes.length/N,first=new Uint32Array(total+1)
  for(let i=0;i<total;i++)first[i+1]=first[i]+nodes[i*N+ncount]
  const from=new Int32Array(total).fill(-1),via=new Uint32Array(total),queue=new Uint32Array(total)
  let head=0,tail=0
  queue[tail++]=0;from[0]=0
  while(head<tail){
    const i=queue[head++]
    for(let e=first[i];e<first[i+1];e++){
      if(edges[e*E+etype]===weak)continue
      const to=edges[e*E+eto]/N
      if(from[to]>=0)continue
      // 약한 표의 값은 열쇠가 살아 있어야 산다. 이름에 그 사실이 적혀 있다.
      const kind=kinds[edges[e*E+etype]]
      if(kind==='internal'&&/ephemeron|part of key/.test(strings[edges[e*E+ename]]??''))continue
      from[to]=i;via[to]=e;queue[tail++]=to
    }
  }
  const label=i=>types[nodes[i*N+ntype]]+' '+strings[nodes[i*N+nname]].slice(0,70)
  const edge=e=>{const k=kinds[edges[e*E+etype]],v=edges[e*E+ename];return k==='element'||k==='hidden'?`[${v}]`:'.'+strings[v].slice(0,70)}
  for(const name of classes){
    let shown=0
    for(let i=0;i<total&&shown<6;i++){
      if(types[nodes[i*N+ntype]]!=='object'||strings[nodes[i*N+nname]]!==name||from[i]<0)continue
      shown++
      const list=[]
      for(let k=i;k;k=from[k])list.push(`    ${edge(via[k])} → ${label(k)}`)
      console.log(`\n${name} #${shown}\n`+list.reverse().join('\n'))
    }
    if(!shown)console.log(`\n${name}: 남은 것이 없음`)
  }
}
if(process.argv[1]===fileURLToPath(import.meta.url))retainers(process.argv[2],process.argv.slice(3))
