import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {deckLevel,deckOffset,donghoApproach,donghoPier,farBridgeDeck,hallimLevel,hanDeckFloor,hanSpans} from '../../../../src/scene/han-crossings.ts'
import {trip} from '../../fixture.mjs'
const [roads]=JSON.parse(gunzipSync(fs.readFileSync(new URL('../../../../public/data/seoul-streets.bin',import.meta.url))))
// 한강 교량과 옥수역 둘레의 실제 도로만 고른다.
const near=r=>hanSpans.some(s=>Math.abs((r[0]-s.x)*s.dx+(r[1]-s.z)*s.dz)<s.length/2+150&&Math.abs((r[1]-s.z)*s.dx-(r[0]-s.x)*s.dz)<s.width+60)
  ||r[0]>3380&&r[0]<3650&&r[1]>2560&&r[1]<2930
const rows=Object.values(roads).flat().filter(near).map(r=>[...r.slice(0,5),+!!r[5]])
const judge=(route,from,dir)=>async()=>{
  const {course:c,input}=await trip(route,from,dir)
  return {input:{...input,rows},output:rows.map(r=>[farBridgeDeck(r,c),donghoPier(r,18.4),...[[r[0],r[1]],[r[2],r[3]]].flatMap(([x,z])=>
    [hanDeckFloor(c,r,x,z)??null,donghoApproach(c,r,x,z)??null,hallimLevel(r,x,z)??null])])}
}
export default {
  spans:()=>({input:null,output:hanSpans.map(s=>[s.name,[s.width,s.spans,s.colour,s.light,s.length,s.dx,s.dz,s.x,s.z],
    Array.from({length:41},(_,i)=>[deckOffset(s,s.length*i/40),deckLevel(s,i/40)])])}),
  K1:judge('K1',0,1),K2:judge('K2',0,1),K3:judge('K3',-1,-1),K4:judge('K4',0,1),Kc:judge('Kc',0,1),Ke:judge('Ke',0,1)
}
