import type {Platform} from '../../course.ts'
import {HALF,type Batch,type ProfilePoint} from '../geometry.ts'
import {lift} from './canopies.ts'
import {vergeLand} from '../verge.ts'
import {canvasMap} from '../materials.ts'
import {guideWay} from '../platform-finish.ts'
import {stationFont} from '../koreanSigns.ts'
import {uLineStreet} from './uline-street.ts'

// Every U Line station is the same elevated hall: one arched roof across both
// tracks, blue rooflights over them, and the concourse on the floor below.
// https://commons.wikimedia.org/wiki/File:U_Line_Dongo_Station.JPG
// All dimensions are photo estimates in metres above the running surface.
/** Three plywood shells on a beam with two white feet, photographs 35472 and
 * 34633. The low backs stand on the s side. */
export function uLineSeats(b:Batch,d:number,x:number,s:number,f:number){
  for(let i=-1;i<=1;i++){
    const at=d+i*.6
    b.box('paint',at,x-s*.02,f+.43,.42,.03,.54,0xd9a94c,0,0,s*.05)
    b.box('paint',at,x+s*.21,f+.56,.03,.25,.54,0xd9a94c,0,0,-s*.25)
  }
  for(const o of [-.3,.3])b.box('steel',d+o,x,f+.5,.3,.05,.05,0xe3e5e4)
  b.box('steel',d,x,f+.37,.07,.06,1.8,0xe3e5e4)
  for(const o of [-.72,.72]){
    b.box('steel',d+o,x,f+.2,.08,.36,.08,0xe3e5e4)
    b.box('steel',d+o,x,f+.025,.42,.05,.08,0xe3e5e4)
  }
  b.face('shadow',d,x,f+.03,1.2,2.8,0,0xffffff,-HALF)
}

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
  storey(b,st,lo,hi,a,z)
}

// The concourse fills the floor below the platforms: pale panels, a window in
// an ochre frame, and one teal V from the eaves to the frame (photographs
// 25065, 44740 and 25063). Lengths are read against the 29 m of glazing above.
function storey(b:Batch,st:Platform,lo:number,hi:number,a:number,z:number){
  const c=b.course,land=vergeLand.get(c),mid=(lo+hi)/2,teal=0x4fb2c6,ochre=0xe0a02d
  // Hoeryong is clad in amber all round (photographs 41808 and 41813).
  const panel=st.stop.code==='U111'?0xd9992b:0xd3d7db
  const below=[a,st.d,z].map(d=>{
    const p=c.frame(d),q=mid*c.layoutSign(d)
    return (land?.ground?.(p.x-p.dz*q,p.z+p.dx*q)??p.y-11)-p.y
  })
  // Leave the height of a lorry over the street.
  const base=Math.max(-6.5,Math.min(-3.4,Math.max(...below)+4.6)),full=base<-5.6
  for(const s of [-1,1]){
    const x=s<0?lo:hi,q=x+s*.13
    const wall=(p:ProfilePoint[],color:number,u=a,v=z)=>b.sweep('base',u,v,s<0?p:p.toReversed(),color,2,6)
    wall([[q,base],[q,-1.24],[x,-1.24]],panel)
    for(const y of [-1.9,-6])if(y>base)b.sweep('paint',a,z,[[q+s*.008,y],[q+s*.008,y+.03]],0xa4abb1,1,6)
    if(!full){wall([[q+s*.02,-1.62],[q+s*.02,-1.24]],ochre);continue}
    const top=-2.05,foot=-5.55,from=a+3.2,to=z-3.2,rim=.34,out=q+s*.17
    const box=(u:number,v:number,y:number,h:number,color:number,depth=.34)=>b.box('paint',(u+v)/2,q+s*depth/2,y+h/2,depth,h,v-u,color)
    if(st.stop.code==='U114')box(from,to,foot,top-foot,ochre,.12)
    box(from,to,top-rim,rim,ochre);box(from,to,foot,rim,ochre)
    box(from,from+rim,foot,top-foot,ochre);box(to-rim,to,foot,top-foot,ochre)
    const sill=foot+1,head=top-rim-.45,w0=b.course.dir*s>0?to-15.5:from+1.4,w1=w0+14
    b.box('glass',(w0+w1)/2,q+s*.14,(sill+head)/2,.04,head-sill,w1-w0,0x3a86a8)
    for(let i=0;i<=9;i++)b.box('steel',w0+(w1-w0)*i/9,q+s*.17,(sill+head)/2,.05,head-sill,.07,0xdfe4e6)
    for(const y of [sill,(sill+head)/2,head])b.box('steel',(w0+w1)/2,q+s*.17,y,.05,.07,w1-w0,0xdfe4e6)
    const v=b.course.dir*s>0?from+4:to-4
    for(const k of [-1,1])b.rod('paint',b.coord(v,out+s*.1,top-.1),b.coord(v+k*2.6,x+s*.55,4.5),.16,teal)
    b.face(nameplate(b,st),b.course.dir*s>0?from+9.5:to-9.5,q+s*.02,-1.64,2.9,.72,s*HALF)
  }
  for(const [d,s] of [[a-.32,-1],[z+.32,1]]){
    const p=[[lo,base],[hi,base],[hi,-1.3],[lo,-1.3]].map(([x,y])=>b.coord(d,x,y))
    if(s>0)b.quad('paint',p[0],p[1],p[2],p[3],0xc6cbd0)
    else b.quad('paint',p[3],p[2],p[1],p[0],0xc6cbd0)
  }
  b.sweep('cement',a-.32,z+.32,[[lo-.13,base],[hi+.13,base]],0x9b9d9c,2.2)
  if(full)uLineStreet(b,st,lo,hi,a,z,base+.1)
}

function nameplate(b:Batch,st:Platform){
  const key='U Line name '+st.stop.code
  if(typeof document==='undefined')return key
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(464,116,(g,w,h)=>{
    g.fillStyle='#d3d7db';g.fillRect(0,0,w,h)
    g.fillStyle='#3a4046';g.textAlign='center';g.textBaseline='middle'
    const name=st.stop.name.replace('경전철','').replace('의정부시청','시청')
    g.font='800 72px '+stationFont(false,name);g.fillText([...name].join(name.length<4?'  ':''),w/2,42,w-20)
    g.font='600 24px '+stationFont(false,st.stop.en);g.fillText(st.stop.en,w/2,98,w-20)
  }))
  b.ownSign(key)
  return key
}

/** Tactile pads and dark stones behind the warning strip at each door. */
export function uLineMarks(b:Batch,doors:number[],edge:number,s:number,f:number,width:number,well?:{d:number}){
  const h=f+.018,near=edge+s*.95,far=edge+s*1.25,tip=edge+s*.79
  if(!doors.length)return
  // A steel drain cover runs along the granite, crossed by narrow red-brown
  // courses between the grey slabs. Their spacing is read off the door pads.
  const from=Math.min(...doors)-2,to=Math.max(...doors)+2,drain=edge+s*1.5
  b.sweep('steel',from,to,[[drain-.05,f+.013],[drain+.05,f+.013]],0x8d9194,1,6.4)
  // The courses cross the whole platform and turn black near the outer wall
  // (photographs 34633, 36518, 36423 and 29351).
  const strip=(d:number,u:number,v:number,color:number)=>{
    const x=edge+s*(s>0?u:v),q=edge+s*(s>0?v:u)
    b.quad('base',b.coord(d-.075,x,f+.012),b.coord(d-.075,q,f+.012),b.coord(d+.075,q,f+.012),b.coord(d+.075,x,f+.012),color)
  }
  const count=Math.round((to-from)/.92),step=(to-from)/count
  for(let i=0;i<count;i++){
    const d=from+(i+.5)*step,end=well&&Math.abs(d-well.d)<7.35?width-2.9:width-.3
    if(end===width-.3)strip(d,width-2.2,end,0x26282b)
    strip(d,1.57,Math.min(end,width-2.2),0x86695a)
    strip(d,.3,.62,0x86695a)
  }
  // The second row of studs lies at one door only, where the ribbed slabs to
  // the stairs begin (36423, 36441). The other doors have the stones alone
  // (29351, 29339).
  if(well){
    const door=guideWay(b,doors,far,edge+s*(width-1.62),well.d-7.52,f,0xffffff)
    if(door!==undefined)b.sweep('bumps',door-.75,door+.75,[[near,h],[far,h]],0xffffff,.3,2)
  }
  for(const d of doors){
    for(const o of [-1,1]){
      const p=(u:number,x:number)=>b.coord(d+o*u,x,h)
      b.quad('base',p(.44,near),p(.59,tip),p(.6,tip),p(.75,near),0x2c2d2f)
      b.quad('base',p(.75,edge+s*2.4),p(.75,edge+s*2.52),p(.87,edge+s*2.52),p(.87,edge+s*2.4),0x35363a)
    }
  }
}

/** Panelled lift shaft past the head of the stairs, with its glass door on the
 * stair side (photographs 29353, 44713 and 6774). Its depth is an estimate. */
export function uLineLift(b:Batch,d:number,x:number,out:number,f:number){
  const wide=2.2,deep=2.4,top=5.2,q=x-out,near=d-deep/2
  b.box('base',d,q,(f+top)/2,wide,top-f,deep,0xcfd5db)
  b.box('steel',d,q,f+.07,wide+.03,.14,deep+.03,0x868b91)
  // Panel joints on the three faces seen from the platform.
  for(let y=f+.9;y<top-.2;y+=.86){
    b.box('paint',near-.004,q,y,wide,.016,.012,0x8a939b)
    b.box('paint',d,q-out*(wide/2+.004),y,.012,.016,deep,0x8a939b)
  }
  b.box('paint',d,q-out*(wide/2+.004),(f+top)/2,.012,top-f,.016,0x8a939b)
  const door=q+out*.4
  b.box('steel',near-.03,door,f+1.1,1.24,2.2,.08,0xc4c9cc)
  b.box('glass',near-.075,door,f+1.05,.98,2.02,.02,0x39454c)
  b.box('steel',near-.09,door,f+1.05,.03,2.02,.02,0xb5bbbe)
  b.box('steel',near-.02,door-out*.86,f+1.08,.15,.34,.04,0xb5bbbe)
}

/** Train display on two black rods over the passage by the doors. */
export function uLineBoard(b:Batch,d:number,x:number,f:number){
  const y=f+2.72
  b.box('rubber',d,x,y,1.62,.46,.16,0x17191b)
  for(const o of [-.38,.38])b.box('steel',d,x+o,(y+6)/2+.1,.05,6-y,.05,0x202325)
  const key='U Line display'
  if(typeof document!=='undefined'&&!b.kit.has(key))b.kit.sign(key,canvasMap(384,100,(g,w,h)=>{
    g.fillStyle='#0c0d0e';g.fillRect(0,0,w,h)
    g.textAlign='center';g.textBaseline='middle';g.font='700 40px '+stationFont(false,'열차 도착 안내')
    g.fillStyle='#ff7a3c';g.fillText('열차 도착 안내',w/2,h/2,w-30)
  }))
  b.ownSign(key)
  b.face(key,d-.085,x,y,1.5,.39,0)
  b.face(key,d+.085,x,y,1.5,.39,Math.PI)
}
