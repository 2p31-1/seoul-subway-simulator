import {type Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'
import type {Form} from './platform-form.ts'

// Stairs that lead from the middle of an island down to another line, as at
// Bokjeong. Position and length are estimates, see docs/seoul-platform-form.md.
const run=.292,rise=.157,count=26,width=2.2,landing=1.7
const drop=count*rise,length=count*run+landing
/** Start of the flight, end of the opening and the sense of the descent. */
export type Opening=Readonly<{top:number,end:number,sign:number,from:number,to:number,half:number}>
/** The far end of the station lies the other way for the reverse train. */
export function transferOpening(form:Form|undefined,d:number,dir:number):Opening|undefined{
  if(form?.down===undefined)return
  const top=d+dir*form.down,end=top+dir*length
  return {top,end,sign:dir,from:Math.min(top,end),to:Math.max(top,end),half:width/2}
}
export function transferStairs(b:Batch,o:Opening,x:number,f:number,y:number,board:string){
  const {top,end,sign,from,to,half}=o,base=f-drop,at=(t:number)=>top+sign*t
  for(let j=0;j<count;j++){
    const h=f-j*rise-rise
    b.box('base',at((j+.5)*run),x,h-.2,width,.4,run+.002,0xaaa49c)
    b.box('steel',at(j*run+.03),x,h+.004,width,.012,.05,0xc0b9aa)
  }
  b.box('granite',at(count*run+landing/2),x,base-.1,width,.2,landing,0xb9b4aa)
  // White tiles line the shaft up to a kerb around the opening.
  const pitch=finishPitch['wall-square']
  for(const o of [-1,1]){
    b.sweep('wall-square',from,to,[[x+o*half,base-.3,.5],[x+o*half,f-1.6,.72],[x+o*half,f+.14]],0xe9e7e1,pitch,3.2)
    b.box('granite',(from+to)/2,x+o*(half+.05),f+.07,.12,.16,length,0xb9b4aa)
    b.rod('steel',b.coord(at(.1),x+o*(half-.08),f+.72),b.coord(at(count*run),x+o*(half-.08),base+.86),.024,0xc4c6c4)
    b.box('lamp',at(count*run*.62),x+o*(half-.02),f-1.05,.04,.1,1.2,0xf2f3ea)
    // Rails of the balustrade along both sides.
    for(const h of [.42,.72,1.02])b.box('steel',(from+to)/2,x+o*(half+.05),f+h,.045,.045,length,0xb4b7b8)
    for(let t=0;t<=6;t++)b.box('steel',at(length*t/6),x+o*(half+.05),f+.58,.05,.92,.05,0x9da1a2)
  }
  const back=(lo:number,hi:number,k:number)=>b.quad('wall-square',b.coord(end,x-half,hi),b.coord(end,x-half,lo),b.coord(end,x+half,lo),b.coord(end,x+half,hi),k,pitch)
  back(base-.1,f-1.6,0xa9a7a2);back(f-1.6,y-.04,0xe4e2dc)
  // Seen from the platform beyond, this wall is the end of the shaft.
  b.box('base',end+sign*.09,x,(f+y)/2,width+.2,y-f,.16,0xdedbd3)
  // Warning studs before the first step and the board above it.
  b.sweep('bumps',Math.min(at(-.75),at(-.45)),Math.max(at(-.75),at(-.45)),[[x-half,f+.014],[x+half,f+.014]],0xffffff,.304,2)
  b.box('rubber',at(-.3),x,f+2.62,2.96,.52,.14,0x22252a)
  for(const k of [-1,1])b.box('steel',at(-.3),x+k*1.2,f+3.05,.03,.36,.03,0x55595c)
  b.plate(board,at(-.3),x,f+2.62,2.88,.48,sign>0?0:Math.PI,.076)
}
