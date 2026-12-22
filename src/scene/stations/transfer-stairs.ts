import * as T from 'three'
import {type Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'
import type {Form} from './platform-form.ts'

// Stairs that lead from the middle of an island down to another line, as at
// Bokjeong. Position and length are estimates, see docs/seoul-platform-form.md.
const run=.292,rise=.157,count=26,landing=1.7
const drop=count*rise,length=count*run+landing
/** Start of the flight, end of the opening and the sense of the descent. */
export type Opening=Readonly<{top:number,end:number,sign:number,from:number,to:number,half:number}>
export type Pit=Opening&{/** Lateral offset of its middle. */x:number}
/** The far end of the station lies the other way for the reverse train. */
export function transferOpening(form:Form|undefined,d:number,dir:number,x=0):Pit|undefined{
  if(form?.down===undefined)return
  return {...openingAt(d+dir*form.down,dir,2.2),x}
}
/** Stairs down beside the wall at x of a side platform. */
export function pitAt(form:Form|undefined,d:number,x:number,sign:number,dir:number):Pit|undefined{
  if(!form?.pit)return
  const [platform,top,sense]=form.pit
  if((platform===dir?1:-1)!==sign)return
  const o=openingAt(d+dir*top,dir*sense,2.4)
  return {...o,x:x+sign*(o.half+.1)}
}
export function openingAt(top:number,sign:number,width:number):Opening{
  const end=top+sign*length
  return {top,end,sign,from:Math.min(top,end),to:Math.max(top,end),half:width/2}
}
type Look={wall:string,tile:number,color:number,/** Panes below the handrail. */glass?:number,/** The side without a balustrade, against the wall. */bare?:number}
// Read on first use, because platform-finish.ts may still be loading.
const white=():Look=>({wall:'wall-square',tile:finishPitch['wall-square'],color:0xe9e7e1})
export function transferStairs(b:Batch,o:Opening,x:number,f:number,y:number,board:string|undefined,look=white()){
  const {top,end,sign,from,to,half}=o,width=half*2,base=f-drop,at=(t:number)=>top+sign*t
  for(let j=0;j<count;j++){
    const h=f-j*rise-rise
    b.box('base',at((j+.5)*run),x,h-.2,width,.4,run+.002,0xaaa49c)
    b.box('steel',at(j*run+.03),x,h+.004,width,.012,.05,0xc0b9aa)
  }
  b.box('granite',at(count*run+landing/2),x,base-.1,width,.2,landing,0xb9b4aa)
  // The wall finish lines the shaft up to a kerb around the opening.
  const {wall,tile,color,glass,bare}=look
  for(const o of [-1,1]){
    b.sweep(wall,from,to,[[x+o*half,base-.3,.5],[x+o*half,f-1.6,.72],[x+o*half,f+.14]],color,tile,3.2)
    b.box('granite',(from+to)/2,x+o*(half+.05),f+.07,.12,.16,length,0xb9b4aa)
    b.rod('steel',b.coord(at(.1),x+o*(half-.08),f+.72),b.coord(at(count*run),x+o*(half-.08),base+.86),.024,0xc4c6c4)
    b.box('lamp',at(count*run*.62),x+o*(half-.02),f-1.05,.04,.1,1.2,0xf2f3ea)
    if(o===bare)continue
    // Rails of the balustrade along the open sides.
    for(const h of glass?[1.05]:[.42,.72,1.02])b.box('steel',(from+to)/2,x+o*(half+.05),f+h,.045,.045,length,0xb4b7b8)
    if(glass!==undefined)b.box('glass',(from+to)/2,x+o*(half+.05),f+.58,.02,.82,length,glass)
    for(let t=0;t<=6;t++)b.box('steel',at(length*t/6),x+o*(half+.05),f+.58,.05,.92,.05,0x9da1a2)
  }
  const back=(lo:number,hi:number,k:number)=>b.quad(wall,b.coord(end,x-half,hi),b.coord(end,x-half,lo),b.coord(end,x+half,lo),b.coord(end,x+half,hi),new T.Color(color).multiplyScalar(k),tile)
  back(base-.1,f-1.6,.72);back(f-1.6,board===undefined?f+.14:y-.04,.98)
  if(board===undefined){
    // The platform stays open beyond, behind a rail.
    b.box('granite',end,x,f+.07,width+.2,.16,.12,0xb9b4aa)
    if(glass!==undefined)b.box('glass',end,x,f+.58,width,.82,.02,glass)
    b.box('steel',end,x,f+1.05,width+.1,.045,.045,0xb4b7b8)
  }else b.box('base',end+sign*.09,x,(f+y)/2,width+.2,y-f,.16,new T.Color(color).multiplyScalar(.95))
  // Warning studs before the first step and the board above it.
  b.sweep('bumps',Math.min(at(-.75),at(-.45)),Math.max(at(-.75),at(-.45)),[[x-half,f+.014],[x+half,f+.014]],0xffffff,.304,2)
  if(board===undefined)return
  b.box('rubber',at(-.3),x,f+2.62,2.96,.52,.14,0x22252a)
  for(const k of [-1,1])b.box('steel',at(-.3),x+k*1.2,f+3.05,.03,.36,.03,0x55595c)
  b.plate(board,at(-.3),x,f+2.62,2.88,.48,sign>0?0:Math.PI,.076)
}
