// guil.ts: 구일역과 안양천 앞뒤 2층 선로.
import {anyangX,guilAxis,guilLimits,guilStation,guilTrack} from '../../../../src/scene/guil.ts'
import {chunks,course,drawn,labels} from './west.mjs'
const list={}
for(const type of ['일반','급행'])for(const dir of [1,-1])list[type+dir]=()=>{
  const {c,input}=course('K1',dir,type),g=guilLimits(c),f=c.line.train.floor-.026,spans=chunks(g.a,g.b,120),ds=[]
  for(let d=g.a;d<g.b;d+=17.9)ds.push(d)
  return {input:{...input,f,spans,ds},output:[[g.a,g.b,g.entry,g.active],ds.map(d=>[0,1,2,3].map(i=>{const p=guilAxis(c,g,d,i);return [p.x,p.y]})),
    [7400,7540.5,7600,7750.25,7900].map(anyangX),spans.map(([a,z])=>drawn(c,b=>guilTrack(b,a,z,g))),drawn(c,b=>guilStation(b,g.st,labels,f))]}
}
export default list
