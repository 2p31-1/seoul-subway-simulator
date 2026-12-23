import {nameStrip,vendors} from './stations/canopies.ts'
import {escalatorPair,escalators} from './stations/escalators.ts'
import type {Course,Platform} from '../course.ts'
import type {signs} from './signs.ts'
import {type Batch,PI,HALF,random} from './geometry.ts'
import {canvasMap} from './materials.ts'
import {gapAt} from './way.ts'
import {roadBody} from './road-models.ts'

type Signs=ReturnType<typeof signs>
type Apron={left:number,right:number}
const green=0x247064,steel=0x8b9698,white=0xd9dad6,blue=0x17648a
type Vehicle='sedan'|'suv'|'truck'|'van'
const vehicles=new Map<Vehicle,ReturnType<typeof roadBody>>()
export function gweParked(b:Batch,d:number,x:number,y:number,yaw:number,kind:Vehicle,paint:number){
  if(!b.kit.has('Seoul road vehicles'))return
  let body=vehicles.get(kind)
  if(!body){
    body=roadBody(kind,kind==='suv'||kind==='sedan')
    vehicles.set(kind,body)
  }
  b.place(body,'Seoul road vehicles',d,x,y,1,1,1,paint,yaw)
}
export const gyeongwonStation=(c:Course,st:Platform)=>c.line.code==='Kc'&&
  (st.stop.code==='K112'||st.stop.code==='K115'||st.stop.code==='K116')

export function gyeongwonAccess(c:Course,st:Platform){
  if(!gyeongwonStation(c,st))return
  return st.d+c.dir*(st.stop.code==='K112'?88:st.stop.code==='K115'?78:0)
}

export function board(b:Batch,text:string,sub:string){
  const k='Gyeongwon station '+text
  if(typeof document==='undefined')return k
  if(!b.kit.has(k))b.kit.sign(k,canvasMap(640,132,(g,w,h)=>{
    g.fillStyle='#144781';g.fillRect(0,0,w,h)
    g.fillStyle='#fff';g.font='bold 68px sans-serif';g.textAlign='center'
    g.fillText(text,w/2,72,w-32)
    g.font='36px sans-serif';g.fillText(sub,w/2,115,w-26)
  }))
  b.ownSign(k)
  return k
}

// Use the photographed end of each platform, rather than putting the
// access bridge and both stair wells in the middle by default.
function stair(b:Batch,st:Platform,x:number,f:number,dir:number,labels:Signs){
  const top=7.17,cap=gyeongwonAccess(b.course,st)!+dir*7.8
  const pair=escalatorPair(b.course.line.code,st.stop.code)
  if(pair!==undefined)return escalators(b,x,f,labels.exit,f+3.6,cap-dir*14.4,top,dir,pair)
  const tread=(top-f)/38,step=.383
  for(let j=0;j<38;j++){
    const d=cap-dir*(j+.5)*step
    b.box('granite',d,x,top-(j+.67)*tread,2.29,tread*1.45,step+.012,0xbfc1b9)
    b.box('steel',d-dir*.17,x,top-(j+.041)*tread,2.29,.021,.04,0x777976)
  }
  const length=step*38
  for(const s of [-1,1]){
    const side=x+s*1.17
    for(const h of [-.2,.98]){
      const a=b.coord(cap,side,top+h),z=b.coord(cap-dir*length,side,f+h)
      b.rod(h>0?'steel':'base',a,z,h>0?.046:.16,h>0?steel:0x808582,h>0?0:.19)
    }
    for(let j=0;j<=12;j++)b.box('steel',cap-dir*length*j/12,side,top+.47-(top-f)*j/12,.054,1.12,.056,steel)
  }
  const d=cap-dir*(length+1.12)
  b.box('bumps',d,x,f+.021,2.24,.038,.41)
  b.box('base',d,x,f+2.55,2.53,.65,.15,0x162434)
  b.face(labels.exit,d-dir*.082,x,f+2.55,2.46,.61,dir>0?0:PI)
  for(const s of [-1,1])b.box('steel',d,x+.83*s,f+3.21,.054,.89,.055,steel)
}

// Seobinggo 416550381, Eungbong 405481030. The north abutments and
// elevators are on the city side. The small windows and framing follow
// the 2017 platform photos by 駅々たり。; dimensions above rail are estimates.
function footbridge(b:Batch,st:Platform,river:boolean){
  const c=b.course,s=c.dir,t=river?99:118
  const at=(u:number)=>st.d+s*u
  const x=(q:number)=>gapAt(c,st.d)/2+s*q
  const lo=river?-14:-27.4,hi=river?11:9,span=hi-lo,l=river?14:18
  const mid=at(t),centre=x((lo+hi)/2)
  const trim=river?0x748f7c:green
  b.box('cement',mid,centre,6.82,span,.77,l,0xa4a19a)
  b.box('base',mid,centre,9.13,span-.32,3.96,l-.38,0xd2d0c7)
  b.box('paint',mid,centre,11.23,span+.61,.31,l+.55,trim)
  for(let j=-3;j<=3;j++)b.box('steel',mid+j*l/7,centre,6.37,span,.19,.26,0x686c6e)
  const sign=board(b,river?'응 봉 역':'서 빙 고 역',river?'Eungbong Station':'Seobinggo Station')
  for(const side of [-1,1]){
    const end=mid+side*l/2
    b.box('steel',end,centre,9.28,span-.45,2.05,.111,0x3f6271)
    for(let i=1;i<span/1.25;i++)b.box('base',end,x(lo+i*1.25),9.28,.087,2.2,.22,white)
    for(const y of [8.21,9.8,10.38])b.box('paint',end,centre,y,span,.099,.16,white)
    b.face(sign,end+side*.16,x(0),9.36,6.69,1.39,side===1?PI:0)
    b.box('base',at(t+side*(l/2-.58)),x(lo+2.1),river?.17:2.72,.8,river?14.05:8.95,1.03,0xb8b6ad)
    // The enclosed landing projects out over the ends of the platforms.
    const a=river?84:94,z=t-l*.5+.13,h=z-a,q=x(side*(river?6.34:7.2))
    b.box('cement',at((a+z)/2),q,6.86,3.91,.61,h+.5,0xaeada9)
    b.box('base',at((a+z)/2),q,10.48,3.99,.19,h+.5,white)
    for(const k of [-1,1]){
      b.box('glass',at((a+z)/2),q+k*1.82,8.78,.063,3.42,h,0x94aeb1)
      for(let u=a;u<z;u+=1.67)b.box('paint',at(u),q+k*1.84,8.72,.094,3.46,.071,0xc6c7c3)
    }
    for(const k of [-1,1])b.box('cement',at(z-.39),q+k*1.54,2.84,.42,8.25,.53,0xacaeab)
  }
  const lift=x(lo-.6)
  b.box('steel',mid,lift,4.92,3.6,12.23,3.38,0x335765)
  for(const q of [-1.73,0,1.73])b.box('steel',mid,lift+q,4.91,.11,12.36,3.54,0x7e9196)
  for(let k=0;k<7;k++)b.box('steel',mid,lift,k*1.79,3.74,.096,3.51,0xa5adad)
  b.box('base',mid,lift,11.26,3.93,.39,3.88,white)
  b.face(sign,mid,lift-s*1.96,9.64,3.33,.71,-s*HALF)
  if(river){
    // The lift and the north stair descend to the lower street below
    // Eungbong Bridge. OSM 405481030 narrows at the last flight.
    b.box('steel',mid,lift,-3.55,3.6,5.41,3.38,0x335765)
    for(const y of [-3.58,-1.79])b.box('steel',mid,lift,y,3.74,.096,3.51,0xa5adad)
    b.box('base',mid,lift-s*1.84,-2.51,.13,2.56,1.91,0xc0c6bf)
    b.box('cement',at(109),x(-15.23),-5.03,6.59,3.04,35.41,0x99988e)
    for(let j=0;j<63;j++){
      const d=at(106+.334*j),h=7.15-j*.172
      b.box('granite',d,x(-11),h,4.21,.223,.361,0xbcb8ab)
      if(j%3!==0)continue
      b.box('steel',d,x(-11),h+3.04,4.53,.19,1.18,0x93a596,0,-s*.476)
      for(const sign of [-1,1]){
        b.box('glass',d,x(-11+sign*2.09),h+1.48,.091,3.42,1.08,0x8ba6ad)
        b.box('steel',d,x(-11+sign*2.12),h+1.47,.132,3.44,.105,0x737d7e)
      }
    }
    b.box('cement',at(127.8),x(-14.41),-4.93,11.64,2.71,4.38,0xa8a699)
  }
  if(!river){
    // The station extends into a translucent covered footbridge over
    // the storage roads, followed by a flight outside the yard.
    const d=at(123),run=41-hi
    b.box('cement',d,x(hi+run/2),6.91,run,.61,4.22,0xb0aea5)
    for(let j=0;j<8;j++){
      const angle=PI*(j+.5)/8
      b.box('glass',d+1.97*Math.cos(angle),x(hi+run/2),8.62+1.95*Math.sin(angle),run,.091,.82,0x61a1cb,0,angle-HALF)
    }
    for(const k of [-1,1]){
      b.box('glass',d+k*2.03,x(hi+run/2),7.97,run,1.67,.082,0x98b7bf)
      b.box('steel',d+k*2.06,x(hi+run/2),7.97,run,.081,.092,steel)
      for(let j=hi;j<=41;j+=2)b.box('steel',d+k*2.04,x(j),8.03,.079,1.89,.083,steel)
      b.box('base',d+k*1.75,x(40),2.81,.73,8.12,.67,0xaaa69d)
    }
    for(let j=0;j<47;j++)b.box('granite',at(123+.342*j),x(40),7.14-j*.165,3.25,.23,.36,0xacaaa3)
    b.box('cement',at(158),x(-31.1),2.03,12.73,6.39,45.1,0xc7c3b9)
    b.box('steel',at(158),x(-31.1),5.31,13.49,.33,45.62,0x64756c)
    for(let i=-6;i<=6;i++)b.box('steel',at(158+3.21*i),x(-24.7),2.54,.124,2.36,2.53,0x45606c)
  }
}

// One window of the Eungbong walls with half a panel on either side (#19673,
// #33961, #26739). Wine-red strips run from the head of the wall over every
// window down to the foot of the panels, so that each panel carries a diamond
// with a bar across it and a small pink and green lozenge on the bar. The
// panes stand back in a sky-blue reveal. The height is read off the 1.2 m
// name plates.
const wine=0x5a2428
function eungbongWall(b:Batch,p:(d:number,x:number,h:number)=>ReturnType<Batch['coord']>,v:number,g:number){
  const sky=0x86bdda,face=9.86,back=10.2,foot=1.2,head=6.15,bar=(foot+head)/2,m=v+g/2,w=v+g,inset=.42
  const half=g/2-inset,peak=head-inset*(head-foot)/(g/2)
  b.quad('base',p(v,face,foot),p(m-half,face,foot),p(m,face,peak),p(v,face,peak),sky)
  b.quad('base',p(m+half,face,foot),p(w,face,foot),p(w,face,peak),p(m,face,peak),sky)
  b.quad('base',p(v,face,peak),p(w,face,peak),p(w,face,6.22),p(v,face,6.22),sky)
  for(const o of [-1,1])b.quad('base',p(m+o*half,face,foot),p(m+o*half,back,foot),p(m,back,peak),p(m,face,peak),0x6f9db6)
  b.quad('glass',p(m-half,back,foot),p(m+half,back,foot),p(m,back,peak),p(m,back,peak),0x93aca6)
  // Flat strips, `t` wide along the wall or, for level ones, up it.
  const strip=(x:number,d:number,h:number,e:number,k:number,t:number,color=wine)=>{
    const [a,c]=h===k?[0,t/2]:[t/2,0]
    b.quad('paint',p(d-a,x,h-c),p(d+a,x,h+c),p(e+a,x,k+c),p(e-a,x,k-c),color)
  }
  const near=face-.03
  strip(near,m,head,v,foot,.11);strip(near,m,head,w,foot,.11)
  strip(near,v,head,v+g/4,bar,.11);strip(near,w,head,w-g/4,bar,.11)
  strip(near,v,bar,v+g/4,bar,.12);strip(near,w-g/4,bar,w,bar,.12)
  const frame=back-.04,at=(h:number)=>half*(peak-h)/(peak-foot)
  for(const o of [-1,1])strip(frame,m+o*(half-.09),foot,m,peak-.2,.2)
  for(const h of [2.25,bar])strip(frame,m-at(h),h,m+at(h),h,.13)
  strip(frame,m,foot,m,bar,.12)
  const mark=near-.02
  b.quad('paint',p(v-.21,mark,bar+.05),p(v+.21,mark,bar+.05),p(v,mark,bar+.33),p(v,mark,bar+.33),0xd9a596)
  b.quad('paint',p(v-.21,mark,bar-.05),p(v+.21,mark,bar-.05),p(v,mark,bar-.33),p(v,mark,bar-.33),0x3f7a5c)
}

// The comb of white triangular roof panels and the blue lattice along
// the Jungnangcheon side are distinctive in the Eungbong aerial view.
function eungbongRoof(b:Batch,st:Platform,labels:Signs,f:number){
  const c=b.course,dir=c.dir,centre=(d:number)=>gapAt(c,d)/2
  const first=st.d-dir*141,last=st.d+dir*92
  const a=Math.min(first,last),z=Math.max(first,last)
  for(const s of [-1,1]){
    const q=(d:number)=>centre(d)+s*9.86
    b.sweep('paint',a,z,[[0,6.22],[s*.99,6.22],[s*.99,6.53],[0,6.53]],0xd8dcdb,1,2,q)
    b.sweep('glass',a,z,[[s*.1,9.11],[s*1.86,8.67]],0xaed4dc,2,2,centre)
    b.sweep('paint',a,z,[[-s*.06,6.1],[-s*.06,6.2]],wine,1.7,2,q)
    const n=24,pitch=(z-a)/n
    for(let i=0;i<n;i++){
      const d=a+i*pitch,e=d+pitch
      const p=(u:number,x:number,h:number)=>b.coord(u,centre(u)+s*x,h)
      const high=p(d,1.82,8.82),low=p(d,10.53,6.43)
      const end=p(e,10.53,6.43),ridge=p(e,1.82,8.82)
      const point=p((d+e)/2,7.61,8.56)
      for(const [v,w] of [[high,low],[low,end],[end,ridge],[ridge,high]])
        b.quad('base',v,w,point,point,i%4===1?0xc2c6c5:0xe1e3df,2.4)
      b.rod('paint',p(d,0,8.98),p(d,10.55,6.25),.108,blue,.194)
      eungbongWall(b,(u,x,h)=>p(u,x,h),d,pitch/2)
      eungbongWall(b,(u,x,h)=>p(u,x,h),d+pitch/2,pitch/2)
      if(i%2){
        const at=d+.03*pitch,x=centre(at)+s*9.74
        b.box('paint',at,x,f+1.72,.04,1.16,.48,0x8f9395)
        b.face(labels.pole,at,x-s*.025,f+1.72,.42,1.1,-s*HALF)
      }
      // Dark ribbed deck and clear strips between the rafters.
      const under=(from:number,to:number,key:string,color:number,light:number)=>
        b.sweep(key,d+from*pitch,d+to*pitch,[[s*1.84,8.75,light],[s*10.45,6.37,light]],color,.8,3.2,centre)
      under(0,.3,'roof-deck',0x7b8083,1.1);under(.3,.46,'base',0xe6edf0,2.1)
      under(.46,.8,'roof-deck',0x7b8083,1.1);under(.8,1,'base',0xe6edf0,2.1)
      for(const k of [.3,.46,.8])b.rod('paint',p(d+k*pitch,1.84,8.68),p(d+k*pitch,9.86,6.42),.07,blue,.16)
      b.rod('steel',p(d,5.41,7.43),p(d,9.86,5.43),.089,steel,.145)
    }
  }
}

// OSM 159603684 wraps the two 848399340/1 islands. The covered Kd
// platform follows the March 2024 Wikimedia platform view, including the
// square ceiling grid, silver columns, and blue 3/4 destination blades.
function wangsimni(b:Batch,st:Platform,f:number,labels:Signs,aprons:Apron[]){
  const c=b.course,s=c.dir,at=(t:number)=>st.d+s*t
  const x=(q:number,d=st.d)=>s===1?q:gapAt(c,d)-q
  const a=at(-131),z=at(153)
  const lo=Math.min(a,z),hi=Math.max(a,z),centre=(d:number)=>x(7,d)
  const shed=(q:number,y:number,v:number,w:number,h:number,paint:number,material='base')=>
    b.sweep(material,lo,hi,[[q-w/2,y-h/2],[q-w/2,y+h/2],[q+w/2,y+h/2],[q+w/2,y-h/2],[q-w/2,y-h/2]],paint,v,2,d=>centre(d))
  shed(0,7.58,3,71.2,1.41,0x777779,'cement')
  for(let u=-126;u<=150;u+=6){
    const d=at(u)
    b.box('steel',d,centre(d),6.74,71.35,.38,.56,0x60625f)
    for(const q of [-26,-16,41.48]){
      if(q===-26&&u>=126)continue // north end of the taxi loop
      b.box('cement',d,x(q,d),2.61,1.26,9.26,1.31,0xb5b8b3)
      b.box('base',d,x(q,d),5.86,1.65,1.01,2.18,0x8c908c)
    }
  }
  const left=19.97,right=28.69,mid=(left+right)/2
  const p=Math.min(at(-88),at(127)),q=Math.max(at(-88),at(127))
  const axis=(d:number)=>x(mid,d)
  const w=(right-left)/2
  b.sweep('cement',p,q,[[-w,-2.53],[-w,f-.081],[w,f-.081],[w,-2.53]],0xa3a3a1,2,1.5,axis)
  b.sweep('granite',p,q,[[-w,f],[w,f]],0xe5e6e3,2.41,1.5,axis)
  for(const sign of [-1,1]){
    const rim=(d:number)=>axis(d)+sign*s*(w-.19)
    const bar=(d:number)=>axis(d)+sign*s*(w-.66)
    b.sweep('bumps',p,q,[[-.15,f+.012],[.15,f+.012]],0xeec546,.6,2,bar)
    b.sweep('base',p,q,[[-.125,f+2.29],[-.125,f+2.93],[.125,f+2.93],[.125,f+2.29]],0xc9cbcb,1,2,rim)
    b.sweep('paint',p,q,[[-.135,f+2.38],[-.135,f+2.46],[.135,f+2.46],[.135,f+2.38]],0xe4b332,1,2,rim)
    b.sweep('glass',p,q,[[0,f+.13],[0,f+2.32]],0x91a9ac,1,2,rim)
    for(let i=0;i<86;i++){
      const d=at(-86.8+2.486*i)
      b.box('steel',d,rim(d),f+1.19,.178,2.41,.16,0xc8c9c8)
      b.box('rubber',d+1.21,rim(d),f+1.19,.061,2.32,.037,0x273231)
      b.box('steel',d,rim(d),f+.11,.15,.21,2.5,0xacb1b4)
    }
    const key=board(b,sign<0?'청량리     ③  →':'←  ④    선릉  기흥  수원  인천',
      sign<0?'Cheongnyangni':'Seolleung    Giheung    Suwon    Incheon')
    for(let u=-78;u<=107;u+=22){
      const d=at(u),r=axis(d)+s*sign*2.14
      b.box('base',d,r,4.11,3.46,.68,.128,0x203a55)
      for(const k of [-1,1]){
        b.face(key,d+k*.071,r,4.11,3.41,.659,k>0?PI:0)
        b.box('steel',d,r+k*1.23,4.99,.036,1.11,.046,0xa09e95)
      }
    }
  }
  for(const q of [6.19,mid]){
    const width=q===mid?8.31:8.17
    const center=(d:number)=>x(q,d)
    // Pale coffers with grey panels hang over the platforms only. Broad ribs
    // cross every 1.29 m, estimated from the piers in the photographs.
    b.sweep('base',lo,hi,[[-width/2,5.59,1.5],[width/2,5.59,1.5]],0x6f7579,1.6,2,center)
    for(const k of [-1,1])b.sweep('base',lo,hi,[[k*width/2,5.5,1.1],[k*width/2,6.2,.7]],0x9aa0a3,1.6,2,center)
    for(let i=-3;i<=3;i++)b.sweep('paint',lo,hi,[[i*1.29-.2,5.53,1.7],[i*1.29+.2,5.53,1.7]],0xcbd0d2,1,2,center)
    for(let u=-86;u<127;u+=1.29){
      const d=at(u)
      b.sweep('paint',d-.2,d+.2,[[-width/2,5.525,1.7],[width/2,5.525,1.7]],0xcbd0d2,1,2,center)
    }
    for(let u=-80;u<=114;u+=9){
      const d=at(u)
      if(q===mid)for(const sign of [-1,1])b.box('lamp',d,center(d)+sign*2.67,5.43,.134,.077,7.86,0xe5e7df)
      if(Math.abs(u)<12)continue
      // Enamelled panels stand on a granite foot with a dark cap.
      b.box('base',d,center(d),3.95,1.06,6.26,1.26,0xccd2d5)
      b.box('base',d,center(d),f+.6,1.12,1.2,1.32,0xaba8a2)
      b.box('rubber',d,center(d),f+.07,1.14,.14,1.34,0x2b2d2f)
      b.box('base',d,center(d),f+1.2,1.14,.07,1.34,0x3f4346)
      for(const y of [2.05,2.95,3.85])b.box('base',d,center(d),f+y,1.064,.012,1.264,0x73787b)
      // Blue name strips look along the platform (33998).
      if(labels.upright)for(const o of [-1,1])nameStrip(b,labels.upright,d,center(d),f+2.45,.632,o,true)
      if(q===mid){
        b.box('base',d+2.6,center(d),f+.48,1.04,.11,2.61,0x977055)
        for(const v of [1.63,3.63])b.box('steel',d+v,center(d),f+.21,.93,.432,.17,steel)
      }
    }
    // Drinks, coffee and snacks in a row between two piers (40098).
    if(q!==mid)vendors(b,at(59.5),center(at(59.5)),f,-s,3,[0xc3c6c7,0x9da2a5,0xe0a81e])
    stair(b,st,x(q),f,s,labels)
  }
  // Single stones in two shades stand out of step over the island (4238,
  // 27986). Size and pitch are estimates from the slabs beside them.
  for(const {left,right} of aprons)for(let i=0,u=-84;u<126;i++,u+=1.8){
    const d=Math.round(at(u)/.6)*.6
    for(let k=0,q=left+1.62+(i%2)*1.2;q+.6<right-1.6;k++,q+=2.4)
      b.sweep('base',d+.006,d+.594,[[q+.006,f+.009],[q+.594,f+.009]],(i+k)%2?0x80878a:0x4b4e51,2.4,.4)
  }
  wangsimniMall(b,st)
}

// OSM 159603684, 1258113340/41 and 1258207418 give the station plan
// and the 20/33/66 m terraces. Roof pitch, ribs, paint and openings
// follow Seoul Institute aerials 06P02201Dc32000, 06P02302Dc62000 and
// 06P02304Dc72000. Distances below run north, offsets run east.
function wangsimniMall(b:Batch,st:Platform){
  const c=b.course,s=c.dir
  const at=(t:number)=>st.d+s*t
  const x=(q:number,d:number)=>s===1?q:gapAt(c,d)-q
  const point=(t:number,q:number,h:number)=>b.coord(at(t),x(q,at(t)),h)
  const box=(mat:string,t:number,q:number,h:number,w:number,height:number,len:number,tint:number)=>{
    const d=at(t)
    b.box(mat,d,x(q,d),h,w,height,len,tint)
  }
  const pink=0xb89479,cream=0xd8c1a6,dark=0x363b3e,ivory=0xe8e6e0,glass=0x355859
  const rgba=[0x9f9b96,0x3a4653,0x222228,0xeeeae3,0xc1c0bb]
  const rng=random(558)
  // The railway runs through the open ground storey. Two parking levels
  // with continuous dark vent strips sit below the light blue top deck.
  for(const [l,r] of [[-131,-65],[-65,6],[6,79],[79,153]]){
    const t=(l+r)/2,len=r-l+.17
    box('base',t,7.52,13.66,71.6,10.89,len,pink)
    box('base',t,7.52,19.15,71.8,.26,len,0x697073)
    for(const side of [-1,1]){
      const q=7.52+side*35.93
      box('base',t,q,19.72,.36,1.31,len,cream)
      for(const y of [10.34,14.58]){
        box('rubber',t,q,y,.23,1.78,len-.55,dark)
        box('cement',t,q,y-.97,.45,.28,len,cream)
      }
      for(let u=l+.14;u<r;u+=5.55)box('base',u,q,13.5,.54,11.36,.55,pink)
    }
  }
  for(const t of [-131.18,153.14]){
    box('base',t,7.52,19.71,71.81,1.28,.41,cream)
    for(const y of [10.34,14.58]){
      box('rubber',t,7.52,y,69.84,1.86,.31,dark)
      box('cement',t,7.52,y-.97,71.73,.31,.53,cream)
    }
    for(let q=-27.96;q<=43.22;q+=5.43)box('base',t,q,13.49,.71,11.37,.64,pink)
  }
  for(const [q,l,r] of [[-12.8,-127,-72],[-.9,-127,-72],[5.1,-127,-72],[17.41,-127,26],
    [23.21,-127,26],[40.26,-127,106]]){
    for(let t=l;t<r-2.61;t+=2.61){
      const d=at(t)
      box('paint',t+1.3,q,19.307,5.44,.04,2.49,0x8398a5)
      box('paint',t,q,19.337,5.49,.038,.094,white)
      if(rng()<.49)continue
      const paint=rgba[Math.floor(rng()*rgba.length)]
      gweParked(b,d+1.31*s,x(q,d),19.343,(rng()<.5?-1:1)*HALF,rng()<.34?'suv':'sedan',paint)
    }
  }
  for(const q of [-8.82,-7.6,-6.38,-5.16,-3.94]){
    const paint=[0xe8e4df,0xb2c75e,0x3d9bb7,0xeab153,0xb35944][Math.round((q+8.82)/1.22)]
    box('paint',-100.1,q,19.31,1.22,.05,58.04,paint)
  }
  // Lower public entrance and tan cinema wing with a recessed glass
  // walkway, roof plant, glazed shaft and perforated equipment screens.
  box('base',-45.31,-7.27,25.91,39.24,13.43,51.59,cream)
  box('base',-45.31,-7.27,32.63,39.72,.43,52.24,pink)
  box('base',5.14,5.02,23.11,13.98,7.82,50.19,cream)
  box('base',4.92,-35.16,15.16,15.77,13.63,65.49,cream)
  box('base',80.46,-34.38,17.44,18.3,18.36,94.58,cream)
  box('base',84.84,-35.82,26.8,15.11,.37,80.41,0x75824a)
  // The west elevation steps out over the passenger drop-off. Keep the
  // road clear beneath the canopy and support it inside the kerb line.
  box('cement',50,-35.77,8.07,15.26,.69,154.91,pink)
  box('base',50,-30.98,3.21,9.97,9.12,154.86,cream)
  box('base',50,-36.04,3.08,.23,7.61,151.63,glass)
  for(let t=-25;t<126;t+=5.61){
    box('cement',t,-36.97,3.12,1.39,9.34,.85,cream)
    box('lamp',t+2.71,-39.92,7.66,.21,.09,4.68,0xfff1ce)
    box('steel',t,-43.14,14.87,.29,12.9,.088,0xaa9381)
  }
  for(const h of [10.09,14.04,17.51]){
    box('base',56.76,-43.64,h,.31,1.89,137.31,0x493e36)
    box('base',56.76,-43.83,h,.16,1.71,136.88,glass)
    box('cement',56.76,-43.96,h-1.12,.78,.32,138.22,cream)
    for(let t=-11;t<=124;t+=2.16)box('steel',t,-43.94,h,.18,1.79,.092,0x896f59)
  }
  for(let t=35;t<=126;t+=3.18)box('base',t,-43.58,22.38,.34,8.01,3.09,0xd7c7ae)
  for(const t of [38.46,122.72])box('base',t,-37.17,27.75,9.17,2.74,5.6,0xe4d7c9)
  if(typeof document!=='undefined'){
    const key='Gyeongwon Wangsimni west elevation'
    if(!b.kit.has(key))b.kit.sign(key,canvasMap(1024,128,(g,w,h)=>{
      g.fillStyle='#e0d6c2';g.fillRect(0,0,w,h)
      g.fillStyle='#373637';g.font='bold 71px sans-serif';g.fillText('e mart',47,87)
      g.fillStyle='#b32720';g.font='bold 72px sans-serif';g.fillText('CGV',391,87)
      g.font='bold 61px sans-serif';g.fillText('ENTER6',684,87)
    }),.71)
    b.ownSign(key)
    const d=at(70.67)
    b.face(key,d,x(-43.83,d),24.17,28.72,3.59,-s*HALF)
  }
  for(const q of [-27.02,12.43]){
    for(const y of [21.54,25.54,29.61]){
      box('base',-45.26,q,y,.26,2.26,48.84,glass)
      box('steel',-45.26,q,y-1.18,.48,.21,49.21,pink)
      for(let i=-69;i< -21;i+=2.43)box('steel',i,q,y,.33,2.27,.09,0x727b71)
    }
  }
  for(const q of [-22.1,-8.52,5.1]){
    for(const t of [-62,-50,-38]){
      box('base',t,q,33.75,9.29,2.15,6.12,0x999d96)
      for(const h of [33.1,33.56,34.02,34.48])box('steel',t-3.17,q,h,8.93,.18,.22,0x525856)
    }
  }
  for(const h of [21.4,24.9])box('base',-71.26,-7.27,h,37.78,2.42,.31,glass)
  for(let q=-25;q<12;q+=2.84)box('base',-71.43,q,23.12,.17,6.51,.31,cream)
  for(const t of [-72.7,-74.1,-75.5])box('steel',t,-6.66,27.4,39.25,.19,1.32,0x97a69d)

  // A narrow green glass landmark sits just south of the dome on the
  // plaza side. Its approximate height follows the original 88 m proposal.
  box('base',16.6,-32.37,47.47,12.52,78.24,13.46,0x235044)
  box('base',16.6,-32.37,86.75,12.74,.38,13.71,0x38534a)
  for(const h of [79.71,81.06,82.41])box('lamp',16.6,-38.95,h,.12,.25,2.26,0xeae9d7)
  for(const t of [15.54,17.66])box('lamp',t,-38.95,81.06,.12,2.87,.24,0xeae9d7)
  for(let h=22;h<86;h+=2.04){
    box('steel',16.6,-32.37,h,12.73,.091,13.67,0x63796f)
  }
  for(let i=-3;i<=3;i++){
    box('steel',16.6,-32.37+i*1.96,54, .086,65.64,13.62,0x547166)
    box('steel',16.6+i*2.1,-32.37,54,12.65,65.64,.093,0x476b62)
  }
  for(const side of [-1,1]){
    for(let i=0;i<6;i++){
      const q=-32.37+side*6.41,h=28.1+i*9.03
      b.rod('steel',point(10.34,q,h),point(22.87,q,h+9.03),.12,0x6a8b7a)
      b.rod('steel',point(22.87,q,h),point(10.34,q,h+9.03),.12,0x6a8b7a)
    }
  }

  // The upper sports hall has a curved skylight carried on white trusses.
  // The eastern support line sits above open parking and recessed glazing.
  box('base',85,4.53,35.62,56.62,19.65,118.49,ivory)
  box('base',85,4.53,22.49,54.63,6.62,118.4,glass)
  for(let u=30;u<145;u+=8.1)box('cement',u,32.73,22.62,.63,6.93,.74,ivory)
  const roof=(t:number,q:number)=>63.51-.00217*(t-114)**2-.00152*(q-4.53)**2
  for(const q of [-23.81,32.87]){
    for(let i=0;i<18;i++){
      const a=25.7+i*6.59,r=a+6.59
      b.quad('base',point(a,q,44.9),point(r,q,44.9),point(r,q,roof(r,q)),point(a,q,roof(a,q)),ivory,2.4)
    }
    for(let i=0;i<11;i++){
      const t=35.74+i*9.91,h=roof(t,q)-3.56,axis=q+Math.sign(q)*.23
      box('base',t,axis,(h+27.45)/2,.38,h-27.45,2.17,0xc0b5a6)
      for(let y=28;y<h;y+=1.04)box('base',t,axis,y,.48,.23,2.19,0xdcd5c8)
    }
  }
  for(const t of [25.69,144.39]){
    const h=roof(t,4.53)
    box('base',t,4.53,(h+44)/2,56.59,h-44,.47,ivory)
    for(let q=-22.45;q<32;q+=2.81)box('base',t,q,(h+27)/2,.37,h-27,.69,0xc3bcad)
    for(let y=29;y<h-1;y+=1.58)box('base',t,4.53,y,56.48,.105,.62,0xd3d0c4)
  }
  for(let i=0;i<14;i++){
    const a=25.69+8.48*i,z=a+8.48
    const rp=(t:number,q:number,h=0)=>point(t,q,roof(t,q)+h)
    for(let j=0;j<10;j++){
      const l=-23.86+j*5.68,r=l+5.68
      b.quad('steel',rp(a,l),rp(z,l),rp(z,r),rp(a,r),i===0||j===9?0xd7d8cc:0x478c85,2)
      b.rod('base',rp(a,l,.24),rp(z,l,.24),.132,ivory)
      b.rod('base',rp(a,l,1.51),rp(a,r,1.51),.121,ivory)
      b.rod('base',rp(a,l,.18),rp(a,r,.18),.153,ivory)
      b.rod('base',rp(a,l,.22),rp(a,l+2.84,1.51),.083,ivory)
      b.rod('base',rp(a,r,.22),rp(a,l+2.84,1.51),.083,ivory)
    }
  }
}

export function gyeongwonHall(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number){
  if(st.stop.code==='K116')return wangsimni(b,st,f,labels,aprons)
  const river=st.stop.code==='K115'
  if(river)eungbongRoof(b,st,labels,f)
  footbridge(b,st,river)
  for(const {left,right} of aprons)stair(b,st,(left+right)/2,f,b.course.dir,labels)
}
