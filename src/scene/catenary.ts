import * as T from 'three'
import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {hanPosition} from './han.ts'

// Common span grid for the station, open line and all Han River decks.
// Approximate dimensions in metres. The contact shoe is modelled in
// train/equipment.ts with its upper face exactly at train.wire.
export const span=30
export const origin=2
export const supportAt=(i:number)=>i*span+origin
export function supports(a:number,z:number,visit:(d:number,i:number)=>void){
  for(let i=Math.ceil((a-origin)/span);supportAt(i)<z;i++)visit(supportAt(i),i)
}
const zinc=0xaab1ac,shade=0x6d7776,bright=0xcbd0c7,porcelain=0x835f42
const copper=0x53433a,messenger=0x4a504f

export function overhead(c:Course,d:number,axis:number,rigid=false){
  const u=(d-origin)/span,i=Math.floor(u),t=u-i
  const roll=c.frame(d).roll*c.layoutSign(d)
  const stagger=rigid?0:(i%2===0?1:-1)*.155*(1-2*t)
  const h=c.line.train.wire
  const x=axis-h*Math.sin(roll)+stagger*Math.cos(roll)
  const y=h*Math.cos(roll)+stagger*Math.sin(roll)
  // Only the messenger and the feeder sag. The tensioned running
  // wire stays on the pantograph, even on a canted curve.
  return {x,y,top:y+1.08-1.84*t*(1-t),feed:axis+1.18,height:6.02-1.14*t*(1-t)}
}

// Break at every dropper, even when streaming splits a span over multiple
// batches. Never approximate the endpoints using a section's midpoint.
export function aerial(b:Batch,a:number,z:number,axis:(d:number)=>number,rigid=false){
  const c=b.course,step=rigid?2.5:5
  const point=(d:number)=>{
    const p=overhead(c,d,axis(d),rigid)
    return {...p,shoe:b.coord(d,p.x,p.y+.013),high:b.coord(d,p.x,p.top),upper:b.coord(d,p.feed,p.height)}
  }
  let p=point(a)
  for(let i=Math.floor((a-origin)/step)+1;;i++){
    const d=Math.min(z,origin+step*i),q=point(d)
    b.rod('base',p.shoe,q.shoe,.013,copper,.026)
    if(rigid){
      const prev=Math.max(a,origin+step*(i-1))
      b.rod('base',b.coord(prev,p.x,p.y+.087),b.coord(d,q.x,q.y+.087),.066,shade,.081)
    }else{
      b.rod('base',p.high,q.high,.014,messenger,.028)
      b.rod('base',p.upper,q.upper,.017,0x474740,.034)
      if(d<z&&i%6!==0)b.rod('base',q.shoe,q.high,.01,shade,.02)
    }
    if(d>=z)break
    p=q
  }
  if(!rigid){
    if((a-origin)%step===0&&(a-origin)%span!==0){
      const q=point(a)
      b.rod('base',q.shoe,q.high,.01,shade,.02)
    }
    return
  }
  // Rigid conductor on the lower storey of Cheongdam Bridge.
  for(let i=Math.ceil((a-origin)/7.5);origin+i*7.5<z;i++){
    const d=origin+i*7.5,q=point(d)
    const y=q.y+.15
    for(const side of [-1,1]){
      b.box('base',d,q.x+side*.54,6.51,.064,.8,.072,shade)
      b.box('base',d,q.x+side*.54,6.87,.27,.085,.22,bright)
    }
    b.box('base',d,q.x,6.11,1.32,.087,.115,zinc)
    b.box('base',d,q.x,(6.11+y)/2,.049,6.11-y,.05,shade)
    insulator(b,d,q.x,y+.18)
    b.box('paint',d,q.x,y,.26,.08,.12,bright)
  }
}

function insulator(b:Batch,d:number,x:number,y:number){
  b.box('base',d,x,y,.085,.38,.085,0x574838)
  for(let k=-2;k<=2;k++)b.box('paint',d,x,y+k*.069,.168,.032,.168,porcelain,k*.33)
}
function mast(b:Batch,d:number,x:number,top:number){
  const leg=.174
  b.box('cement',d,x,.096,.72,.99,.8,0xb7b4a6)
  b.box('base',d,x,.617,.62,.09,.6,shade)
  for(const s of [-1,1]){
    b.box('base',d,x+s*leg,(top+.65)/2,.075,top-.63,.24,zinc)
    for(const sign of [-1,1]){
      b.box('base',d+sign*.137,x+s*leg,(top+.65)/2,.12,top-.63,.036,bright)
      b.box('base',d+sign*.21,x+s*.216,.7,.054,.125,.054,shade)
    }
  }
  const n=Math.ceil((top-.66)/.51)
  for(let i=0;i<n;i++){
    const off=i%2?leg:-leg
    const y=.66+i*(top-.66)/n
    b.rod('base',b.coord(d,x-off,y),b.coord(d,x+off,y+(top-.66)/n),.024,shade,.052)
  }
  for(const y of [.87,3.4,5.71,top])b.box('base',d,x,y,.47,.089,.36,zinc)
  b.box('base',d,x,1.67,.39,.51,.35,0x6e746d)
  for(let i=0;i<3;i++)b.box('paint',d,x,1.48+i*.17,.407,.074,.37,0xe4b642)
}
function headspan(b:Batch,d:number,left:number,right:number,y:number){
  const width=right-left,center=(left+right)/2,depth=width>21?.78:.48
  const count=Math.max(6,Math.ceil(width/(depth*1.9)))
  for(const side of [-1,1]){
    const at=d+side*.18
    for(const h of [y,y+depth])b.box('base',at,center,h,width+.36,.075,.097,side===1?shade:zinc)
    for(let j=0;j<count;j++){
      const x=left+j*width/count
      b.rod('base',b.coord(at,x,j%2?y+depth:y),b.coord(at,x+width/count,j%2?y:y+depth),.024,zinc,.055)
    }
  }
  for(const x of [left,right])b.box('base',d,x,y+depth/2,.33,depth+.1,.54,shade)
}
export function suspension(b:Batch,d:number,axis:number,s:number,top:number){
  const c=b.course,p=overhead(c,d,axis)
  const {x,y,feed}=p
  const arm=x+s*.96
  // Adjustable drop tube, diagonal stay, registration arm and grips.
  const bar=(u:number,h:number,v:number,k:number,r:number,color:number)=>
    b.rod('base',b.coord(d,u,h),b.coord(d,v,k),r,color,2*r)
  bar(arm,top,arm,y+.23,.036,zinc)
  bar(arm+s*.91,top,arm,y+.37,.035,shade)
  bar(arm,y+.29,x,y+.073,.028,zinc)
  bar(arm,p.top,x-.22*s,p.top,.03,zinc)
  bar(x,p.top,x,y+.062,.012,shade)
  insulator(b,d,arm,top-.24)
  b.box('base',d,arm,top,.22,.089,.48,shade)
  b.box('paint',d,x,y+.049,.097,.074,.116,0xa28562)
  b.box('base',d,x,p.top,.1,.089,.122,bright)
  // The feeder has its own suspension and is never a free wire.
  bar(feed,top,feed,p.height,.026,shade)
  for(let k=0;k<3;k++)b.box('paint',d,feed,p.height+.083+k*.063,.125,.035,.125,0x73543b)
  b.box('base',d,feed,top,.18,.065,.44,shade)
}

const concretePole=new T.CylinderGeometry(.355,.5,1,12)
function bracket(b:Batch,d:number,axis:number,post:number){
  // Tapered concrete pole, band clamps, tie and compression tube.
  const s=post>axis?1:-1,reach=axis-s*1.42
  b.place(concretePole,'base',d,post,3.39,.38,7.43,.38,0xaca89e)
  b.box('cement',d,post,.02,.61,.86,.67,0x948f81)
  for(const y of [1.21,3.84,4.16,6.32,6.87]){
    b.pole('base',d,post,y,.196,.071,shade)
  }
  b.box('base',d,(post+reach)/2,6.36,Math.abs(reach-post),.083,.089,zinc)
  b.rod('base',b.coord(d,post,4.15),b.coord(d,post-s*1.27,6.36),.046,zinc,.095)
  b.rod('base',b.coord(d,post,6.88),b.coord(d,reach,6.36),.026,shade,.052)
  b.box('paint',d,post,1.95,.34,.55,.37,0x474b49)
  for(let k=-1;k<=1;k++)b.box('paint',d,post,1.95+k*.171,.35,.071,.38,0xdea32d)
  suspension(b,d,axis,s,6.36)
}

/** Portal shared by station roofs, yard fans, and bridge approaches. */
export function support(b:Batch,d:number,rails:number[],left:number,right:number){
  if(!b.course.line.train.wire)return
  const width=right-left
  const level=6.36
  const c=b.course,station=c.nearest(d),open=Math.abs(station.d-d)>station.half+20
  const live=Array.from(new Set(rails)).sort((a,b)=>a-b)
  const han=c.track.han
  if(open&&live.length===2&&width<11&&/^K[1c-fhi]/.test(c.line.code)&&
    (!han||hanPosition(han,d)<0||hanPosition(han,d)>1)){
    bracket(b,d,live[0],left)
    bracket(b,d,live[1],right)
    return
  }
  const columns=[left,right]
  // Break up very wide yard portals only where a gap between tracks
  // leaves room for the intermediate footings. Never plant a mast on
  // an island platform.
  if(open&&width>27){
    for(let i=1;i<live.length;i++){
      const x=(live[i]+live[i-1])/2
      if(live[i]-live[i-1]>7.2&&columns.every(p=>Math.abs(x-p)>11))columns.push(x)
    }
  }
  for(const x of columns)mast(b,d,x,level+(width>21?.91:.63))
  headspan(b,d,left,right,level)
  for(let i=0;i<live.length;i++){
    const x=live[i]
    if(i&&x-live[i-1]<.18)continue
    suspension(b,d,x,x<(left+right)/2?-1:1,level)
  }
}

export function hanSupport(b:Batch,d:number,tracks:number[]){
  const h=b.course.track.han!
  const truss=hanPosition(h,d)>=.45
  // The two single-track bridges start on a common abutment. Until
  // they separate only the outside edges have room for a steel mast.
  const pairs=Math.abs(tracks[1]-tracks[0])<6.4?[[0,1],[2,3],[4,5]]:[[0],[1],[2,3],[4,5]]
  for(const indices of pairs){
    const rails=indices.map(i=>tracks[i])
    const center=(rails[0]+rails.at(-1)!)/2
    const half=rails.length===1?2.83:5.16
    if(!truss){
      support(b,d,rails,center-half,center+half)
    }else{
      // Fasten the cross-arm to the two continuous upper chords instead
      // of creating a second row of free-standing portals inside the truss.
      const top=rails.length===1?7.22:8.04
      b.box('base',d,center,top-.19,half*2,.16,.26,shade)
      for(const side of [-1,1]){
        b.rod('base',b.coord(d,center+side*half,top),b.coord(d,center+side*(half-1.24),6.37),.054,zinc,.098)
        b.box('base',d,center+side*(half-1.24),(top+6.34)/2,.091,top-6.34,.09,shade)
      }
      b.box('base',d,center,6.37,half*2-1.9,.12,.21,zinc)
      for(const x of rails)suspension(b,d,x,x<center?-1:1,6.37)
    }
  }
}
