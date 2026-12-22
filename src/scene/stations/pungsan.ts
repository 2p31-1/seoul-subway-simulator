import type {Batch,ProfilePoint} from '../geometry.ts'
import type {Course,Platform} from '../../course.ts'
import {bankSurface,railFoot} from '../rail-ground.ts'
import {gapAt} from '../way.ts'

// Pungsan lies in a cutting between two walls of split stone, with a strip of
// empty track bed between each platform and its wall. Photographs are listed
// in docs/seoul-station-survey.md. The height is read off the canopy, the
// ends of the walls follow the terrain model.
const station=(c:Course)=>/^KcS?$/.test(c.line.code)?c.stations?.find(s=>s.stop.code==='K325'):undefined
export const pungsan=(c:Course,st:Platform)=>/^KcS?$/.test(c.line.code)&&st.stop.code==='K325'

// Top of the wall above the rail, by distance towards Baengma from the stop.
const crest:[number,number][]=[[-400,.5],[-300,2.4],[-170,4.6],[-90,6.3],[90,6.3],[180,4.8],[300,2.6],[400,.5]]
export function stoneTop(u:number){
  if(u<=crest[0][0]||u>=crest.at(-1)![0])return .5
  const i=crest.findIndex(([q])=>u<=q),[p,h]=crest[i-1],[q,y]=crest[i]
  return h+(y-h)*(u-p)/(q-p)
}
/** Reach of the terrain cut beside the walls, instead of a broad valley.
 *  Sinchon on the branch to Seoul Station has its own tiled walls. */
export function stoneCut(c:Course,d:number):[number,number]|undefined{
  const st=station(c),sinchon=c.line.code==='KcS'?c.stations?.find(s=>s.stop.code==='P314'):undefined
  if(sinchon&&Math.abs(d-sinchon.d)<sinchon.half+20)return [34,84]
  return st&&Math.abs(d-st.d)<400?[34,84]:undefined
}

const stone=0xcdc6b7,joint=0x8f897c,relief=0xdad5ca
export function stoneWalls(b:Batch,st:Platform,lo:number,hi:number){
  const c=b.course,dir=c.dir,gap=gapAt(c,st.d)
  const top=(d:number)=>stoneTop((d-st.d)*dir)
  const from=st.d-398,to=st.d+398
  for(const s of [-1,1]){
    // Clear of the platform by the width of the lifted track.
    const reach=(s<0?-lo:hi-gap)+4.7
    const axis=(d:number)=>s<0?-reach:gapAt(c,d)+reach
    const side=(points:ProfilePoint[])=>s>0?points:points.map(([x,y,k])=>[-x,y,k] as ProfilePoint).reverse()
    const lift=(d:number,_:number,y:number)=>y===99?top(d):y===98?top(d)-.5:y
    b.sweep('stone',from,to,side([[-.35,-1.4],[0,99],[.45,99],[.45,98]]),stone,2.6,8,axis,undefined,false,undefined,0,lift)
    // Courses of split blocks, on the slight batter of the face.
    for(let y=.2;y<6;y+=.9){
      const h=(d:number)=>Math.min(y,top(d)-.08),q=(d:number)=>axis(d)-s*(.37-.35*(h(d)+1.4)/(top(d)+1.4))
      b.sweep('paint',from,to,side([[0,0],[0,.05]]),joint,2,14,q,undefined,false,undefined,0,(d,_,v)=>h(d)+v)
    }
    // Carved panels of cranes and reeds, two courses above the platform.
    for(let u=-81;u<=81;u+=9){
      const d=st.d+dir*u,x=axis(d)-s*.24
      b.box('base',d,x,3.25,.12,1.5,3.9,relief)
      for(const [o,y,l,t] of [[-1.1,3.35,1.1,.3],[-.55,3.6,.9,-.5],[.35,3.15,1.2,.24],[1.05,3.45,.9,-.42]])
        b.rod('base',b.coord(d+o-l/2,x-s*.07,y-t/2),b.coord(d+o+l/2,x-s*.07,y+t/2),.05,0xb9b2a4,.1)
      for(const o of [-1.7,-1.5,1.6])b.box('base',d+o,x-s*.07,3.1,.05,1,.05,0xb9b2a4)
    }
    // Cable pipes along the foot, rail on the coping and grass above.
    for(const y of [.05,.3])b.sweep('steel',from,to,side([[-.62,y],[-.62,y+.12],[-.5,y+.12]]),0xa7a9a5,2,8,axis)
    for(const y of [.55,1.05])b.sweep('steel',from,to,side([[.2,y],[.2,y+.05],[.25,y+.05]]),0x8f9896,2,8,axis,undefined,false,undefined,0,(d,_,v)=>top(d)+v)
    for(let d=from+1.6;d<to;d+=3.2)b.box('steel',d,axis(d)+s*.22,top(d)+.53,.05,1.08,.05,0x8f9896)
    b.sweep(bankSurface(b),from,to,side([[.45,1],[5,1],[40,0]]),0xffffff,23,8,axis,undefined,false,undefined,0,
      (d,x,y)=>y===1?top(d)-.42:Math.min(top(d)-.42,railFoot(c,d,axis(d)+x,top(d)-1.3)+.85))
    // Grass has taken the bed of the lifted track.
    b.sweep(bankSurface(b),st.d-st.half-4,st.d+st.half+4,side([[-4.65,-.72],[-2.4,-.55],[-.3,-.66]]),0xe9e2c8,9,8,axis)
  }
}
