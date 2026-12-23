import {HALF,PI,type Batch} from '../geometry.ts'
import type {Hall} from './gyeongin-halls.ts'

/** Street front below a hall over the tracks: glazed bays between piers, and
 *  doors under a blue name band in the middle bays. Soyosan (#25122), Deokgye
 *  (#24936), Seokgye (#28298), Baegun (#25133) and Singil (#24478).
 *  `x` is the wall and s points to the street. */
export function hallFront(b:Batch,a:number,z:number,x:number,s:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const low=-1.7,high=1.2,mid=(a+z)/2,n=Math.max(1,Math.floor((z-a-3)/4.6))
  b.sweep('cement',a+.6,z-.6,[[x+s*.06,low-.5],[x+s*.06,low+.02]],0x8f8c85,2.4,8,axis)
  for(let i=0;i<=n;i++){
    const d=mid+(i-n/2)*4.6
    b.box('front-panel',d,axis(d)+x+s*.06,(low+high)/2,.24,high-low,.62,hall.wall)
  }
  // A door bay lies on the centre line of the front.
  const centre=n%2?mid:mid+2.3
  for(let i=0;i<n;i++){
    const d=mid+(i-(n-1)/2)*4.6,q=axis(d)+x+s*.05,door=Math.abs(d-centre)<.1
    for(const y of [low+.05,high-.05,...door?[low+2.2]:[low+.75]])b.box('steel',d,q,y,.09,.08,3.98,0x9ba1a3)
    for(const o of door?[-1.96,-1.2,0,1.2,1.96]:[-1.96,-.66,.66,1.96])b.box('steel',d+o,q,(low+high)/2,.09,high-low,.07,0x9ba1a3)
    if(door)for(const o of [-.12,.12])b.box('steel',d+o,q+s*.08,low+1.05,.03,.5,.03,0xd7dbdc)
  }
  if(hall.portal){portal(b,centre,axis(centre)+x,s,low,hall.portal,band);return}
  if(!band)return
  const q=axis(centre)+x+s*1.12
  b.box('paint',centre,q,2.36,.16,1.02,8.2,0xb9bebf)
  b.face(band,centre,q+s*.092,2.36,8.06,.94,s*HALF)
}

/** Porch in front of the doors: two piers, a lintel with the name band and a
 *  crown. Jungdong (#25332, #30891) has a mint arch, Bugae (#18974, #28226)
 *  brown stone under a white glazed barrel, Onsu (#28296, #28299) a tiled
 *  gable. The depth and the width are estimates. */
function portal(b:Batch,d:number,x:number,s:number,low:number,{paint,crown,fill}:NonNullable<Hall['portal']>,band?:string){
  const deep=2.1,half=4.75,under=1.55,top=2.75,q=x+s*deep
  const key=crown==='arch'?'base':'front-panel'
  for(const k of [-1,1]){
    b.box(key,d+k*half,q-s*.32,(low+under)/2,.62,under-low,.74,paint)
    b.box('base',d+k*half,q-s*.32,low+.12,.68,.24,.8,0x4a4643)
  }
  b.box(key,d,q-s*.3,(under+top)/2,.6,top-under,half*2+.74,paint)
  for(const k of [-1,1])b.box(key,d+k*(half+.07),x+s*(deep-.6)/2,(under+top)/2,deep-.6,top-under,.6,paint)
  b.box('base',d,x+s*deep/2,top+.07,deep+.16,.14,half*2+.9,0x9d9a93)
  b.box('base',d,x+s*deep/2,under-.03,deep-.5,.06,half*2-.6,0xc9c5ba)
  for(const k of [-2.6,0,2.6])b.box('lamp',d+k,x+s*deep/2,under-.075,.9,.04,.3,0xfff4dd)
  // The crown is an extruded outline standing on the lintel.
  const n=crown==='gable'?2:12,r=crown==='gable'?2.7:2.35,rise=crown==='gable'?1.75:2.35
  const at=(i:number,k:number)=>crown==='gable'?[d+(i-1)*r*k,top+.14+(i===1?rise*k:0)] as const
    :[d-r*k*Math.cos(Math.PI*i/n),top+.14+rise*k*Math.sin(Math.PI*i/n)] as const
  const back=crown==='barrel'?x:q-s*.62
  for(const [face,k,colour,mat] of [[q,1,paint,key],[q+s*.02,.72,fill,crown==='barrel'?'glass':'base']] as const)for(let i=0;i<n;i++){
    if(crown==='gable'&&k<1)continue
    const [u0,y0]=at(i,k),[u1,y1]=at(i+1,k),foot=top+.14
    const p=[b.coord(u0,face,foot),b.coord(u1,face,foot),b.coord(u1,face,y1),b.coord(u0,face,y0)] as const
    if(s>0)b.quad(mat,p[0],p[1],p[2],p[3],colour,2.4)
    else b.quad(mat,p[1],p[0],p[3],p[2],colour,2.4)
  }
  for(let i=0;i<n;i++){
    const [u0,y0]=at(i,1),[u1,y1]=at(i+1,1)
    b.quad('base',b.coord(u0,q,y0),b.coord(u1,q,y1),b.coord(u1,back,y1),b.coord(u0,back,y0),crown==='barrel'?fill:paint,2.4)
    b.quad('base',b.coord(u1,q,y1),b.coord(u0,q,y0),b.coord(u0,back,y0),b.coord(u1,back,y1),crown==='barrel'?fill:paint,2.4)
  }
  if(crown!=='barrel')for(let i=0;i<n;i++){
    const [u0,y0]=at(i,1),[u1,y1]=at(i+1,1),foot=top+.14
    const p=[b.coord(u0,back,foot),b.coord(u1,back,foot),b.coord(u1,back,y1),b.coord(u0,back,y0)] as const
    if(s>0)b.quad(key,p[1],p[0],p[3],p[2],paint,2.4)
    else b.quad(key,p[0],p[1],p[2],p[3],paint,2.4)
  }
  if(band)b.face(band,d,q+s*.012,(under+top)/2,8.06,.94,s*HALF)
}

/** Street stairs under a glazed barrel, running down beside the building:
 *  Sinimun (#18967), Hankuk Univ. of Foreign Studies (#18968), Wolgye
 *  (#20242), Baegun (#18975, #25335), Dohwa (#18943, #18945), Ganseok (#18554,
 *  #18942) and Juan (#19391, #25958). `top` is the
 *  upper end, `way` the running sense downhill. */
export function barrelStair(b:Batch,top:number,way:number,x:number,s:number,high:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const inner=.3,outer=3.9,low=-1.7,half=(outer-inner)/2,middle=(outer+inner)/2
  const flights=3,steps=Math.round((high-low)/flights/.168),rise=(high-low)/flights/steps,go=.3,rest=1.5
  const at=(t:number,u:number,y:number)=>b.coord(top+way*t,axis(top+way*t)+x+s*u,y)
  // Sheets and side walls are seen from the street and from the stairs.
  const both=(key:string,p:ReturnType<typeof at>[],color:number,tile?:number)=>{
    b.quad(key,p[0],p[1],p[2],p[3],color,tile);b.quad(key,p[3],p[2],p[1],p[0],color,tile)
  }
  // Nodes of the walking line, from the landing at the hall downwards.
  const nodes:[number,number][]=[[0,high],[1.6,high]]
  for(let k=0;k<flights;k++){
    const [t,y]=nodes[nodes.length-1]
    for(let i=0;i<steps;i++)b.box('granite',top+way*(t+(i+.5)*go),axis(top+way*(t+(i+.5)*go))+x+s*middle,y-(i+1)*rise-.02+rise/2,outer-inner-.3,rise,go+.02,0xb7b3aa)
    nodes.push([t+steps*go,y-steps*rise])
    if(k<flights-1)nodes.push([t+steps*go+rest,y-steps*rise])
  }
  const arch=Array.from({length:9},(_,i)=>{
    const a=Math.PI*i/8
    return [middle-half*Math.cos(a),2.2+1.15*Math.sin(a)] as const
  })
  const frame=0xdde1dd,roof=hall.porch!
  const rib=(t:number,y:number,r=.045)=>{
    for(let i=1;i<arch.length;i++)b.rod('paint',at(t,arch[i-1][0],y+arch[i-1][1]),at(t,arch[i][0],y+arch[i][1]),r,frame)
    for(const u of [inner,outer])b.rod('paint',at(t,u,y-.25),at(t,u,y+2.2),r,frame)
  }
  for(let k=1;k<nodes.length;k++){
    const [p,h]=nodes[k-1],[q,g]=nodes[k],n=Math.max(1,Math.round((q-p)/1.7))
    for(let j=0;j<n;j++){
      const t0=p+(q-p)*j/n,t1=p+(q-p)*(j+1)/n,y0=h+(g-h)*j/n,y1=h+(g-h)*(j+1)/n
      for(let i=1;i<arch.length;i++)both('steel',[at(t0,arch[i-1][0],y0+arch[i-1][1]),at(t1,arch[i-1][0],y1+arch[i-1][1]),at(t1,arch[i][0],y1+arch[i][1]),at(t0,arch[i][0],y0+arch[i][1])],roof)
      for(const u of [inner,outer]){
        both('front-panel',[at(t0,u,y0-.42),at(t1,u,y1-.42),at(t1,u,y1+.95),at(t0,u,y0+.95)],hall.wall,2.4)
        both('steel',[at(t0,u,y0+.95),at(t1,u,y1+.95),at(t1,u,y1+2.2),at(t0,u,y0+2.2)],roof)
      }
      both('cement',[at(t0,inner,y0-.42),at(t1,inner,y1-.42),at(t1,outer,y1-.42),at(t0,outer,y0-.42)],0x8f8c86,2.4)
      rib(t0,y0)
    }
    if(q-p<2)b.box('granite',top+way*(p+q)/2,axis(top+way*(p+q)/2)+x+s*middle,h-.06,outer-inner-.1,.12,q-p+.06,0xb7b3aa)
    // Two posts carry each landing above the street.
    if(q-p<2&&h>1)for(const u of [inner+.3,outer-.3]){
      const d=top+way*(p+q)/2
      b.box('cement',d,axis(d)+x+s*u,(h-.4-3.4)/2,.42,h-.4+3.4,.42,0xb3b0a8)
    }
  }
  // The upper end is closed; the mouth carries a stouter hoop and the name.
  const [end,foot]=nodes[nodes.length-1]
  both('front-panel',[at(0,inner,high-.42),at(0,outer,high-.42),at(0,outer,high+2.2),at(0,inner,high+2.2)],hall.wall,2.4)
  for(let i=1;i<arch.length;i++)both('steel',[at(0,middle,high+2.2),at(0,middle,high+2.2),at(0,arch[i][0],high+arch[i][1]),at(0,arch[i-1][0],high+arch[i-1][1])],roof)
  rib(end,foot,.13)
  if(!band)return
  const d=top+way*(end+.02),q=axis(d)+x+s*middle
  b.box('paint',d,q,foot+2.42,3.46,.46,.1,0xb9bebf)
  b.face(band,d+way*.06,q,foot+2.42,3.36,.392,way>0?PI:0)
}
