// The exact route order, stopping pattern and door sides were exported by
// routes.mjs. Keep PA wording in the web application's single source.
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import db from '../../../public/data/seoul.json' with {type:'json'}
import {departure} from '../../../src/seoul/network.ts'
import {bulletin} from '../../../src/seoul/announcement-scripts.ts'
import {transferMusic} from '../../../src/seoul/transfer-music.ts'

const out=process.argv[2]
const routes=JSON.parse(readFileSync(join(out,'routes.json'),'utf8'))
const lines=[],trains=new Map()
const pronunciation=text=>text.replaceAll('GTX-A','지티엑스 에이').replaceAll('SRT','에스알티')
  .replaceAll('KTX','케이티엑스').replaceAll('4.19','사일구')
  .replace(/[1-9](?=호선|가|터미널)/g,n=>'영일이삼사오육칠팔구'[+n])
function script(event,sim){
  const {ko,en}=bulletin(event,sim)
  if(/[\r\n\t]/u.test(ko+en)||/undefined|null/u.test(ko+en)||/[가-힣]/u.test(en))
    throw Error('Inconsistent PA '+JSON.stringify([ko,en]))
  return [pronunciation(ko),en]
}
for(const {key,dir,stops} of routes){
  const base=db[key==='K9X'?'K9':key]
  const {plan}=departure(db,key,dir>0?0:base.stops.length-1,dir)
  const {code,number}=plan.line.train
  trains.set(key,[key,code,number].join('\t'))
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
    const {transfer,korail}=bulletin('approach',arrival)
    if(!approach[0]||!approach[1])throw Error('Missing bilingual PA '+key+' '+current.stop.name)
    lines.push([key,dir,current.index,...script('close',sim),...script('depart',first),
      ...script('depart',sim),...approach,
      // Transfer music, and the earlier cue Simulation gives an interchange.
      transfer?korail?'korail':'metro':'',
      +!!(current.stop.transfers?.length||['강동','성수'].includes(current.stop.name))].join('\t'))
  }
}
writeFileSync(join(out,'announcement.tsv'),lines.join('\n'))
writeFileSync(join(out,'trains.tsv'),[...trains.values()].join('\n'))
// Render the two transfer cues with the web module, as 24 kHz stereo PCM16.
for(const korail of [false,true]){
  let buffer
  const node={connect(){},disconnect(){},start(){},gain:{},set buffer(b){buffer=b}}
  transferMusic({state:'running',currentTime:0,createBufferSource:()=>node,createGain:()=>node,
    createBuffer(channels,length,rate){
      if(channels!==2||rate!==24000)throw Error('Unexpected transfer music format')
      const data=[new Float32Array(length),new Float32Array(length)]
      return {length,getChannelData:i=>data[i]}
    }},korail,1,1)
  const [l,r]=[buffer.getChannelData(0),buffer.getChannelData(1)]
  const pcm=Buffer.alloc(4*l.length)
  for(let i=0;i<l.length;i++){
    pcm.writeInt16LE(Math.round(l[i]*32767),4*i)
    pcm.writeInt16LE(Math.round(r[i]*32767),4*i+2)
  }
  writeFileSync(join(out,'transfer-'+(korail?'korail':'metro')+'.pcm'),pcm)
}
console.log(routes.length+' directional routes, '+lines.length+' PA stops')
