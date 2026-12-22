import type {Platform} from '../../course.ts'
import type {Batch,ProfilePoint} from '../geometry.ts'
import {lift} from './canopies.ts'

// Every U Line station is the same elevated hall: one arched roof across both
// tracks, blue rooflights over them, and the concourse on the floor below.
// https://commons.wikimedia.org/wiki/File:U_Line_Dongo_Station.JPG
// All dimensions are photo estimates in metres above the running surface.
export const uLineHall=(route:string,id:string)=>route.startsWith('Kj')&&(/^U1(1\d|2[0-5])$/.test(id)||id==='임시')

const spring=4.98,rise=2.05,overhang=.72
export const uLineEave=4.86

export function uLineRoof(b:Batch,st:Platform,lo:number,hi:number,a:number,z:number,edge:number,beam:number,soffit:number){
  // The temporary platform stands in a plain steel shed inside the depot.
  const depot=st.stop.code==='임시'
  // The deck faces the lit platform. Lift the surveyed photo colour, which
  // was taken against the sky, by the same factor as the Korail canopies.
  soffit=lift(soffit)
  const mid=(lo+hi)/2,half=(hi-lo)/2+overhang
  const top=(x:number)=>spring+rise*(1-((x-mid)/half)**2)
  const line=(from:number,to:number,n:number,drop=0)=>
    Array.from({length:n+1},(_,i)=>{
      const x=from+(to-from)*i/n
      return [x,top(x)-drop] as ProfilePoint
    })
  const trim=depot?0x8f979b:0x74c3d2,start=a-.5,end=z+.5
  // City Hall and the provincial office have narrower rooflights.
  const span=/^U1(14|20)$/.test(st.stop.code)?.21:.36
  const bay=(z-a)/Math.ceil((z-a)/7.3),light=half*span
  const cover=(from:number,to:number,u:number,v:number,n:number)=>{
    b.sweep('base',from,to,line(u,v,n),0x9fa9ae,2)
    b.sweep('roof-deck',from,to,line(v,u,n,.07),soffit,.8,3.2,undefined,()=>1.5)
  }
  cover(start,end,mid-half,mid-light,5)
  cover(start,end,mid+light,mid+half,5)
  if(depot)cover(start,end,mid-light,mid+light,4)
  else{
    // The solid strips over the arches part the rooflights bay by bay.
    let from=start
    for(let d=a+bay/2;d<z+bay;d+=bay){
      const last=d>z
      cover(from,last?end:d+.46,mid-light,mid+light,4)
      if(last)break
      const until=Math.min(d+bay-.46,z-.5)
      if(until>d+.5)b.sweep('dangsan-skylight',d+.46,until,line(mid-light,mid+light,4),0x5cb4dc)
      from=until
    }
    for(const t of [-1,-.5,0,.5,1]){
      const x=mid+t*light,y=top(x)-.05
      b.sweep('paint',start,end,[[x-.03,y],[x-.03,y-.09],[x+.03,y-.09],[x+.03,y]],0xa9bac3)
    }
    for(let d=a+bay/2+.46+1.5;d<z-1;d+=1.5){
      if(Math.abs((d-a-bay/2)/bay-Math.round((d-a-bay/2)/bay))*bay<.6)continue
      const p=line(mid-light,mid+light,2,.09)
      for(let i=1;i<p.length;i++)b.rod('paint',b.coord(d,p[i-1][0],p[i-1][1]),b.coord(d,p[i][0],p[i][1]),.04,0xa9bac3,.045)
    }
  }
  // Purlins below the metal deck.
  for(const s of [-1,1])for(const t of [.56,.78]){
    const x=mid+s*t*half,y=top(x)-.07
    b.sweep('paint',a,z,[[x-.05,y],[x-.05,y-.13],[x+.05,y-.13],[x+.05,y]],beam)
  }
  for(let d=a+bay/2;d<z;d+=bay){
    const p=line(lo+.3,hi-.3,10,.24)
    for(let i=1;i<p.length;i++)b.rod('paint',b.coord(d,p[i-1][0],p[i-1][1]),b.coord(d,p[i][0],p[i][1]),.17,beam,.2)
    for(const s of [-1,1])for(const q of [1.15,2.75]){
      const x=(s<0?-edge:mid*2+edge)+s*q,y=top(x)-1.16
      b.box('steel',d+bay/2-(d+bay>z?bay:0),x,y+.55,.02,1.02,.02,0x5d6468)
      b.pole('base',d+bay/2-(d+bay>z?bay:0),x,y,.1,.24,0xdfe3e3)
      b.pole('lamp',d+bay/2-(d+bay>z?bay:0),x,y-.13,.085,.03,0xfff2da)
    }
  }
  if(depot)for(const x of [lo+.09,hi-.09])for(let d=a+bay/2;d<z;d+=bay)b.box('paint',d,x,1.75,.18,6.3,.3,beam)
  for(const s of [-1,1]){
    const x=mid+s*half,y=top(x)
    b.sweep('paint',start,end,s<0?[[x,y-.34],[x,y+.1],[x+.12,y+.1]]:[[x-.12,y+.1],[x,y+.1],[x,y-.34]],trim)
    b.sweep('paint',start,end,s<0?[[x+.7,y-.12],[x,y-.34]]:[[x,y-.34],[x-.7,y-.12]],trim)
  }
  // End walls close the platforms and leave the tracks open between two fins.
  const post=edge+1.12
  for(const [d,s] of [[a-.32,-1],[z+.32,1]]){
    const face=(p:ProfilePoint[],color:number,off=0)=>{
      const q=p.map(([x,y])=>b.coord(d+s*off,x,y))
      b.quad('paint',q[0],q[1],q[2],q[3],color)
      b.quad('paint',q[3],q[2],q[1],q[0],color)
    }
    const arc=line(mid-half,mid+half,12)
    for(let i=1;i<arc.length;i++){
      const [u,v]=[arc[i-1],arc[i]]
      face([[u[0],u[1]-.62],[v[0],v[1]-.62],[v[0],v[1]+.14],[u[0],u[1]+.14]],trim,.09)
    }
    for(const k of [-1,1]){
      const inner=k<0?-post:mid*2+post,outer=k<0?lo:hi
      if(depot)continue
      const [u,v]=k<0?[outer,inner]:[inner,outer]
      face([[u,-1.3],[v,-1.3],[v,top(v)-.5],[u,top(u)-.5]],0xd0d6dc)
      for(const y of [.1,1.5,2.9,4.3])b.box('paint',d+s*.012,(u+v)/2,y,v-u,.022,.02,0x858d96)
      b.box('paint',d,inner,(top(inner)-1.2)/2,.42,top(inner)+1.2,.62,trim)
    }
  }
  if(depot)return
  // Upper edge of the concourse storey: the ochre band under the windows.
  for(const s of [-1,1]){
    const x=s<0?lo:hi,q=x+s*.13
    const strip=(p:ProfilePoint[],color:number)=>b.sweep('base',a,z,s<0?p:p.toReversed(),color)
    strip([[x,-1.24],[q,-1.24],[q,-1.62],[x,-1.62]].toReversed() as ProfilePoint[],0xe0a02d)
    strip([[x,-2.86],[x,-1.62]],0xd9dee1)
  }
  b.sweep('cement',a,z,[[lo,-2.86],[hi,-2.86]],0x9b9d9c,2.2)
}

/** Tactile pads and dark stones behind the warning strip at each door. */
export function uLineMarks(b:Batch,doors:number[],edge:number,s:number,f:number){
  const h=f+.018,near=edge+s*.95,far=edge+s*1.25,strip=edge+s*.79
  if(!doors.length)return
  // A steel drain cover runs along the granite, crossed by narrow red-brown
  // courses between the grey slabs. The course spacing is estimated.
  const from=Math.min(...doors)-2,to=Math.max(...doors)+2,drain=edge+s*1.5
  b.sweep('steel',from,to,[[drain-.05,f+.013],[drain+.05,f+.013]],0x8d9194,1,6.4)
  for(let i=1;i<doors.length;i++)for(const k of [.35,.65]){
    const d=doors[i-1]+(doors[i]-doors[i-1])*k
    if(doors[i]-doors[i-1]<2)continue
    b.quad('base',b.coord(d-.06,edge+s*1.57,f+.012),b.coord(d-.06,edge+s*2.6,f+.012),b.coord(d+.06,edge+s*2.6,f+.012),b.coord(d+.06,edge+s*1.57,f+.012),0x7d6659)
  }
  for(const d of doors){
    b.sweep('bumps',d-.75,d+.75,[[near,h],[far,h]],0xffffff,.3,2)
    for(const o of [-1,1]){
      const p=(u:number,x:number)=>b.coord(d+o*u,x,h)
      b.quad('base',p(.44,near),p(.59,strip),p(.6,strip),p(.75,near),0x2c2d2f)
      b.quad('base',p(.75,edge+s*2.4),p(.75,edge+s*2.52),p(.87,edge+s*2.52),p(.87,edge+s*2.4),0x35363a)
    }
  }
}
