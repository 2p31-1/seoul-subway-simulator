// 송전탑과 전봇대. 실제 자료에서 고른 칸을 꾸며 낸 비탈 위에 세운다.
import * as T from 'three'
import {gunzipSync} from 'node:zlib'
import fs from 'node:fs'
import {Batch} from '../../../../src/scene/geometry.ts'
import {Clearance} from '../../../../src/scene/clearance.ts'
import {PowerLines,powerSag} from '../../../../src/scene/powerlines.ts'
import {trip,surfaces} from '../../fixture.mjs'
const file=new URL('../../../../public/data/seoul-power.bin',import.meta.url)
const [nodes,spans]=JSON.parse(gunzipSync(fs.readFileSync(file)).toString())
const key=(x,z)=>Math.floor(x/250)*8192+Math.floor(z/250)
// 원본과 같은 순서로 칸을 나눈다.
const grids=[new Map(),new Map()]
const cell=(x,z,kind)=>{const g=grids[+(kind>=2)],k=key(x,z);if(!g.has(k))g.set(k,{supports:[],spans:[]});return g.get(k)}
nodes.forEach(([x,z,,kind],i)=>cell(x,z,kind).supports.push(i))
for(const pair of spans){const [a,b]=pair.map(i=>nodes[i]);cell((a[0]+b[0])/2,(a[1]+b[1])/2,Math.max(a[3],b[3])).spans.push(pair)}
const land={ground:(x,z)=>.054*x+.017*z+3*Math.sin(x*.01),water:(x,z)=>(Math.floor(x/90)+Math.floor(z/70))%11===0,
  onTrack:(x,z,w,l,a)=>Math.abs(x%400)<6+w*.1+a*.01}
const run=(route,high,pick)=>async()=>{
  const {course:c,input}=await trip(route),kit=await surfaces()
  const lines=new PowerLines(new T.Scene(),c,kit,land,new Clearance(c))
  // 앱에서는 선로가 먼저 놓여 공용 물체의 회전 순서가 YXZ로 남는다.
  new Batch(c,kit).box('base',0,0,0,1,1,1)
  const near=new Set();for(let d=0;d<c.length;d+=100){const p=c.frame(d);near.add(key(p.x,p.z))}
  const chosen=[...grids[high]].filter(([k,v],i)=>near.has(k)&&v.spans.length||pick(v,i)).slice(0,60)
  return {input:{...input,high:!!high,cells:chosen.map(e=>e[0])},output:chosen.map(([,v])=>lines.build(nodes,v,!!high).group)}
}
const four=v=>v.supports.some(i=>nodes[i][5]>=4&&nodes[i][3]>=3)
export default {street:run('K5',0,(_,i)=>i%900===0),towers:run('K5',1,(_,i)=>i%40===0),large:run('Kb',1,four),
  sag:()=>({input:null,output:[[40,false],[400,false],[300,true],[900,true]].map(a=>powerSag(...a))})}
