// The exact route order, stopping pattern and door sides were exported by
// routes.mjs. Keep PA wording in the web application's single source.
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import db from '../../../public/data/seoul.json' with {type:'json'}
import {departure} from '../../../src/seoul/network.ts'
import {bulletin} from '../../../src/seoul/announcement-scripts.ts'

const out=process.argv[2]
const routes=JSON.parse(readFileSync(join(out,'routes.json'),'utf8'))
const lines=[]
const pronunciation=text=>text.replaceAll('GTX-A','지티엑스 에이').replaceAll('SRT','에스알티')
  .replaceAll('KTX','케이티엑스').replaceAll('4.19','사일구')
  .replace(/[1-9](?=호선|가|터미널)/g,n=>'영일이삼사오육칠팔구'[+n])
function script(event,sim,rate=1){
  const {ko,en}=bulletin(event,sim,rate)
  if(/[\r\n\t]/u.test(ko+en)||/undefined|null/u.test(ko+en)||/[가-힣]/u.test(en))
    throw Error('Inconsistent PA '+JSON.stringify([ko,en]))
  return [pronunciation(ko),en]
}
for(const {key,dir,stops} of routes){
  const base=db[key==='K9X'?'K9':key]
  const {plan}=departure(db,key,dir>0?0:base.stops.length-1,dir)
  const course={dir,doorSide:s=>stops[s.index].side}
  const calls=stops.map((s,index)=>{
    const stop=plan.line.stops[dir>0?index:stops.length-1-index]
    if(stop.name!==s.name||stop.code!==s.code)throw Error('Station order mismatch '+JSON.stringify([key,dir,index,s,stop]))
    return {stop,index}
  }).filter(s=>stops[s.index].serve)
  for(const [i,current] of calls.entries()){
    const target=calls[i+1]??current
    const sim={plan,course,calls,current,target,final:calls.at(-1)}
    const arrival={...sim,target:current}
    const first={...sim,calls:calls.slice(i)}
    const approach=script('approach',arrival)
    if(!approach[0]||!approach[1])throw Error('Missing bilingual PA '+key+' '+current.stop.name)
    lines.push([key,dir,current.index,...script('close',sim),...script('depart',first),
      ...script('depart',sim),...approach,...script('approach',arrival,2)].join('\t'))
  }
}
writeFileSync(join(out,'announcement.tsv'),lines.join('\n'))
console.log(routes.length+' directional routes, '+lines.length+' PA stops')
