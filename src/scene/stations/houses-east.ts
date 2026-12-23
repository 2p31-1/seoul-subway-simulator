import {glazed,joints,pale,tiled,white,type Labels,type Site} from './house-parts.ts'

// Stations at the eastern ends of the Gyeongui-Jungang and Gyeongchun Lines,
// read from the photographs in docs/seoul-station-survey.md. Depths are
// estimates: only the fronts and the track side are pictured.

/** Yongmun: a stone gate under a wide tiled roof, with stepped wings. */
export function yongmun(s:Site,labels:Labels){
  const stone=0xd3c3ba,front=8,eave=15.4,soffit:[number,number]=[0xd9dad6,0xecece8]
  s.box('base',0,0,3.5,26,16,8.6,stone)
  s.box('base',0,front+.5,3.2,10.4,1.2,8.4,0xcbbab1)
  for(let i=0;i<10;i++){
    // Voussoirs of the blind arch over the doors.
    const p=(k:number,r:number):[number,number,number]=>[-r*Math.cos(Math.PI*k/10),front+1.13,2.2+r*Math.sin(Math.PI*k/10)]
    s.quad(i%2?0xb9a79d:0xc2b0a6,p(i,3.3),p(i+1,3.3),p(i+1,3.75),p(i,3.75))
  }
  for(const o of [-1,1])s.box('base',o*3.52,front+1.1,.8,.45,.1,2.8,0xbeaca2)
  s.box('rubber',1.3,front+1.12,1.1,2,.06,2.2,0x26282b)
  s.box('paint',-1.4,front+1.12,1.5,1.7,.06,1.1,0x9fc0b4)
  joints(s,0,front+.02,26,-.4,7.4,1.2)
  // Glass behind lattice screens above the stone.
  s.box('base',0,-.3,11.4,24.6,14.8,7.4,0xc8cccb)
  for(const o of [-1,1]){
    glazed(s,0,o*7.12-.3,24.2,7.9,9.2,1.5,0x6aa3a6)
    s.box('paint',0,o*7.13-.3,12,24.2,.1,5.4,0x55636a)
    for(let y=9.5;y<14.8;y+=.55)s.box('base',0,o*7.2-.3,y,24.2,.08,.13,0xd6d8d5)
    for(let i=0;i<=30;i++)s.box('base',-12.1+i*24.2/30,o*7.22-.3,12,.13,.08,5.4,0xd6d8d5)
    for(const u of [-12.6,-5.6,5.6,12.6])s.box('base',u,o*7.7-.3,u*u>100?7.4:11,.75,.75,u*u>100?16.4:8.8,white)
  }
  s.box('base',0,front-.35,12.3,8,.2,2.2,0xa9aeb0)
  tiled(s,0,0,15.4,10.6,eave,18.4,'u',0xdcd9d0,soffit)
  for(const o of [-1,1]){
    // Each wing steps down away from the gate.
    s.box('base',o*17.4,-1,3.2,9,12,8,stone)
    s.box('base',o*16.6,-1,8.6,7.4,11.4,3.2,0xc8cccb)
    glazed(s,o*17,5.1,7.6,7.2,10,1.3,0x5d9aa0)
    tiled(s,o*17,-1,5.6,7.6,10.3,12.6,'u',0xdcd9d0,soffit)
    s.box('base',o*25.4,-2,2,8,9,5.6,stone)
    glazed(s,o*25.4,2.6,6.8,2.6,4.6,1.3,0x5d9aa0)
    tiled(s,o*25.4,-2,5.2,6.2,5,7.2,'u',0xdcd9d0,soffit)
  }
  // Blue pylon beside the forecourt.
  s.box('paint',-14.5,front+5,3.4,1.5,.4,7.6,0x2357a5)
  if(labels.exterior)s.sign(labels.exterior,0,front-.1,12.3,7.4,1.48)
}

/** Jipyeong: a glazed stair hall under a falling parapet, and a brick wing. */
export function jipyeong(s:Site,labels:Labels){
  const front=6,top=(u:number)=>10.6-.13*(u+13)
  // Trapezoid from u to w, following the parapet.
  const wall=(color:number,u:number,w:number,lo:number,v:number,drop=0)=>
    s.quad(color,[u,v,lo],[w,v,lo],[w,v,top(w)-drop],[u,v,top(u)-drop])
  wall(0xdfddd4,-13,10,-.6,front);wall(0xdfddd4,-13,10,-.6,-front)
  s.quad(0xb9bab6,[-13,-front,top(-13)],[10,-front,top(10)],[10,front,top(10)],[-13,front,top(-13)])
  for(const u of [-13,10])s.quad(0xe4e2da,[u,-front,-.6],[u,front,-.6],[u,front,top(u)],[u,-front,top(u)])
  for(const v of [front+.05,-front-.05]){
    wall(0x6f7f83,-10.6,9.4,4.3,v,.7)
    for(let i=0;i<=16;i++){
      const u=-10.6+i*20/16
      s.box('steel',u,v,(4.3+top(u)-.7)/2,.07,.14,top(u)-5,0xb7bfbf)
    }
    for(let y=5.4;y<9.4;y+=1.05){
      const w=Math.min(9.4,(10.6-.7-y)/.13-13)
      s.box('steel',(w-10.6)/2,v,y,w+10.6,.14,.06,0xb7bfbf)
    }
  }
  // Open entrance in the end wall, under a gridded window.
  s.box('paint',-13.04,-.4,2,.08,7,3.6,0x5a4238)
  s.box('paint',-13.05,-.4,6.2,.08,7,4,0x7d8a8c)
  for(let i=0;i<=5;i++)s.box('steel',-13.1,-3.9+1.4*i,6.2,.1,.07,4,0xc3c9c8)
  for(let i=0;i<=4;i++)s.box('steel',-13.1,-.4,4.2+i,.1,7,.07,0xc3c9c8)
  s.box('paint',-13.2,-.4,4,.3,7.6,.5,0x2357a5)
  const brick=0x8a6152
  s.box('base',17,-.2,3.6,14,11.4,8.4,brick)
  s.box('base',17,-.2,7.9,14.3,11.7,.25,0xc9c6bd)
  for(const u of [12.6,16.9,21.4])for(const v of [5.53,-5.93]){
    s.box('base',u,v,5.6,1.7,.08,1.7,0xe5e2da)
    s.box('paint',u,v+Math.sign(v)*.03,5.6,1.2,.08,1.2,0x59686f)
  }
  s.box('base',9,front+1,3,26,2.2,.16,0xb9bcb9)
  s.box('paint',4,front+.04,1.2,1.1,.06,2.3,0xd9dbd8)
  if(labels.exterior)s.sign(labels.exterior,-5.4,front+.32,7.6,6.4,1.28)
}

/** Chuncheon: a bowed glass front of three storeys under a green gable. */
export function chuncheon(s:Site,labels:Labels){
  const back=-8,half=25,bulge=8.5,n=20
  const bow=(k:number,o=0):[number,number]=>{
    const t=2*k/n-1
    return [(half+o)*t,1+(bulge+o)*(1-t*t)]
  }
  const band=(color:(k:number)=>number,lo:number,hi:number,o=0,q=o)=>{
    for(let k=0;k<n;k++){
      const [u,v]=bow(k,o),[w,x]=bow(k+1,o),[U,V]=bow(k,q),[W,X]=bow(k+1,q)
      s.quad(color(k),[u,v,lo],[w,x,lo],[W,X,hi],[U,V,hi])
    }
  }
  s.box('base',0,(back+1)/2,6.6,2*half,1-back,14.4,pale)
  // Ground floor, set back beneath the drum.
  band(k=>k>7&&k<13?0x2c3436:k%2?0x7b9a9b:0x86a5a5,-.6,3.6,-1.2)
  band(()=>0xc9cbc8,3.6,3.6,-1.2,.5);band(()=>white,3.6,5,.5)
  band(k=>k%3?0x3f8a8b:0x57a09d,5,12.2,0);band(()=>0xd4d6d2,12.2,12.2,0,.6)
  for(let j=0;j<4;j++){
    band(()=>white,12.2+.42*j,12.45+.42*j,.6)
    band(()=>0x8d9391,12.45+.42*j,12.62+.42*j,.35)
  }
  band(()=>0xc6c5bd,13.9,14.7,.6)
  for(let k=0;k<n;k++){
    const [u,v]=bow(k,.6),[w,x]=bow(k+1,.6)
    s.quad(0xb4b5b0,[u,v,14.7],[w,x,14.7],[w,back,14.7],[u,back,14.7])
  }
  for(let k=0;k<=n;k++){
    const [u,v]=bow(k,.06)
    s.rod([u,v,5],[u,v,12.2],.05,0xc9d6d4)
    if(k===n)continue
    const [w,x]=bow(k+1,.3)
    for(const y of [7.3,9.7])s.rod([bow(k,.3)[0],bow(k,.3)[1],y],[w,x,y],.09,0xe2e6e3)
  }
  s.box('paint',0,9.95,4.3,8.4,.1,.95,0x2357a5)
  // Gable: two green slopes carried above the roof on white posts.
  for(const [y,color] of [[0,0x3f9a78],[-.35,0xe4e6e2]] as const){
    s.quad(color,[-1.5,back+1,20.6+y],[-1.5,8,20.6+y],[-11,8,15.6+y],[-11,back+1,15.6+y])
    s.quad(color,[-1.5,back+1,20.6+y],[-1.5,8,20.6+y],[6.4,8,15.3+y],[6.4,back+1,15.3+y])
  }
  s.rod([-1.5,8,20.45],[-11,8,15.45],.3,0x3f9a78);s.rod([-1.5,8,20.45],[6.4,8,15.15],.3,0x3f9a78)
  for(const u of [-6,2.4])s.box('base',u,6.6,16,.6,.6,3.4,white)
  // Lower wings along the viaduct.
  for(const o of [-1,1]){
    s.box('base',o*42,-3,5,34,10,11.2,pale)
    joints(s,o*42,2.02,34,3.4,10.4,1.2)
    glazed(s,o*42,2.06,31,6.2,8.6,1.9,0x54888b)
    s.box('base',o*42,-2.8,10.7,34.6,10.8,.3,0xb9bbb6)
    for(let i=0;i<6;i++)s.box('base',o*(27.6+5.8*i),2.3,1.4,.6,.6,4,0xc9c8c1)
  }
  if(labels.exterior)s.sign(labels.exterior,0,10.5,12.6,10.5,2.1)
}

/** Cheonmasan: a folded pale shell with cut openings and red portals. */
export function cheonmasan(s:Site,labels:Labels){
  const front=8,back=-8,shell=0xc9d0da
  // Parapet falls from the left and runs out into a prow on the right.
  const line:[number,number][]=[[-33,14.8],[-14,13.6],[6,11.8],[24,10.4],[31,9.6]]
  for(let i=1;i<line.length;i++){
    const [u,y]=line[i-1],[w,h]=line[i],foot=i===line.length-1?6.6:-.6
    s.quad(shell,[u,front,i===line.length-1?5:foot],[w,front+(i===4?1.4:0),foot],[w,front+(i===4?1.4:0),h],[u,front,y])
    s.quad(0xaeb4ba,[u,back,y],[w,back,h],[w,front+(i===4?1.4:0),h],[u,front,y])
    // Grey visor and glass storey facing the platforms.
    s.quad(0x8e8c8d,[u,back-1.6,y-.2],[w,back-1.6,h-.2],[w,back-1,h-1.5],[u,back-1,y-1.5])
    s.quad(0xa5a3a3,[u,back-1.6,y-.2],[w,back-1.6,h-.2],[w,back,h],[u,back,y])
    s.quad(0x787778,[u,back-1,y-1.5],[w,back-1,h-1.5],[w,back,h-1.5],[u,back,y-1.5])
  }
  s.box('base',-4.5,back+.2,3.4,57,.4,8,0xc9cbcc)
  glazed(s,-4.5,back-.06,56,7.4,8.9,2.2,0x6fa3a2)
  s.box('base',-33,0,6.8,.3,16,14.8,shell);s.box('base',24,0,4.6,.3,16,10.4,shell)
  // Diagonal joints of the shell.
  for(let u=-30;u<22;u+=3.4){
    s.rod([u,front+.03,9.6],[u+2.6,front+.03,12],.025,0x98a1ad)
    s.rod([u+2.6,front+.03,9.6],[u,front+.03,12],.025,0x98a1ad)
  }
  // Slanted openings with chamfered corners.
  for(const [p,color] of [
    [[[-27,5.6],[-13.4,5.6],[-11.6,7],[-14.4,8.4],[-24.6,9.6],[-26,9]],0x4b5a63],
    [[[-23.4,.2],[-9,.2],[-9,3.6],[-21,3.9],[-23.4,2.4]],0x4b5a63],
    [[[3,.2],[15.6,.2],[14.8,3.4],[13,4],[3,3.7]],0x4b5a63],
    [[[6,5.4],[20.4,5.4],[18.6,6.9],[8,6.6]],0x55656e]
  ] as [[number,number][],number][]){
    const [cu,cy]=p.reduce(([a,b],[u,y])=>[a+u/p.length,b+y/p.length],[0,0])
    for(let i=0;i<p.length;i++){
      const [u,y]=p[i],[w,h]=p[(i+1)%p.length]
      s.quad(color,[cu,front+.05,cy],[u,front+.05,y],[w,front+.05,h],[cu,front+.05,cy])
      s.rod([u,front+.08,y],[w,front+.08,h],.09,0x8d959e)
    }
  }
  for(let i=0;i<5;i++)s.box('steel',-21.6+2.7*i,front+.1,2,.07,.08,3.4,0xaab4b8)
  for(let i=0;i<4;i++)s.box('steel',4.6+2.7*i,front+.1,2,.07,.08,3.4,0xaab4b8)
  s.box('rubber',-3,front+.06,1.8,9,.1,3.6,0x262c31)
  for(const u of [-7.6,1.6])s.box('paint',u,front+.4,1.9,1.9,.9,4.2,0xc22c2c)
  s.box('paint',-3,front+.5,3.9,8,.8,.7,0x2357a5)
  // Tubular shelter across the forecourt.
  const arc=6
  for(let i=0;i<arc;i++){
    const p=(k:number):[number,number]=>[front+9-1.9*Math.cos(Math.PI*k/arc),3.3+.9*Math.sin(Math.PI*k/arc)]
    const [v,y]=p(i),[x,h]=p(i+1)
    s.quad(i%2?0x99a6b4:0xa6b2be,[-28,v,y],[20,v,y],[20,x,h],[-28,x,h])
  }
  for(let u=-27;u<20;u+=5.8)for(const o of [-1.7,1.7])s.rod([u,front+9+o,-.6],[u,front+9+o,3.35],.07,0xaeb3b6)
  if(labels.exterior)s.sign(labels.exterior,3.4,front+.3,8.9,8.4,1.68)
}

/** Sinnae: a tall panelled block with a blue clerestory and a dark roof. */
export function sinnae(s:Site,labels:Labels){
  const front=6.6,a=11
  s.box('base',0,0,6.2,2*a,2*front,13.8,0xe3e5e8)
  s.box('base',0,-.3,14.6,2*a-1,2*front-.8,3.2,0xd8dbdf)
  for(const v of [front+.02,-front-.02])joints(s,0,v,2*a,.4,13,1.2)
  for(const v of [front-.6,-front-.0])for(const u of [-7,0,7])glazed(s,u,v,5.8,13.3,15.9,1.45,0x44688f)
  s.box('base',0,front+.2,13.1,2*a+.4,.6,.35,0xa9adb1)
  // The roof tips up towards the forecourt.
  const y=(v:number)=>17+.09*v,p=(u:number,v:number,o:number):[number,number,number]=>[u,v,y(v)+o]
  const w=a+1.6,f=front+2.2
  s.quad(0x55504e,p(-w,-f,.5),p(w,-f,.5),p(w,f,.5),p(-w,f,.5))
  s.quad(0x6b6563,p(-w,-f,-.3),p(w,-f,-.3),p(w,f,-.3),p(-w,f,-.3))
  for(const v of [-f,f])s.quad(0x4a4644,p(-w,v,-.3),p(w,v,-.3),p(w,v,.5),p(-w,v,.5))
  for(const u of [-w,w])s.quad(0x4a4644,p(u,-f,-.3),p(u,f,-.3),p(u,f,.5),p(u,-f,.5))
  glazed(s,-1.6,front+.05,5.8,5.6,8.2,1.45,0x44688f)
  for(const u of [-9,-6.2])glazed(s,u,front+.05,1.4,5.8,7.8,1.4,0x44688f)
  for(let i=0;i<9;i++)s.box('base',8.2,front+.06,6.6+.55*i,4,.1,.16,0xc3c7cb)
  s.box('base',7,front+1.2,4.3,6.4,2.8,.3,0x4a4644)
  s.box('rubber',7,front+.06,1.6,4.6,.1,3.2,0x22272b)
  s.box('paint',7,front+.2,3.3,4.8,.3,.5,0x2357a5)
  for(const u of [-9,-6,-3])s.rod([u,front+7,-.6],[u,front+7,12.5],.06,0xc3c7c9)
  if(labels.exterior)s.sign(labels.exterior,1.4,front+.3,10.6,6,1.2)
}
