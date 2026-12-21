import type {Platform} from '../course.ts'
import {type Batch,PI} from './geometry.ts'
import type {Apron} from './openStation.ts'
import {underpassDrop} from './platform-access.ts'
import {railFoot} from './rail-ground.ts'
import type {signs} from './signs.ts'

type Signs=ReturnType<typeof signs>
const concrete=0xbdbdb5,frame=0xc4c2b8,metal=0xb3b7ba,glass=0x384d58

// Seoul Metro, Dangsan concourse plan (2022.07, drawings 343–345/443),
// station guide OA-11984 and rail depth OA-13305. The two gate lines,
// rooms either side of the centre passage and landings are approximated.
// Distances along the inner loop are positive towards Hapjeong.
export function dangsanConcourse(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,gap:number){
  const lo=aprons[0].left,hi=aprons[1].right,c=gap/2
  const dir=b.course.dir,side=dir*b.course.layoutSign(st.d)
  const at=(t:number)=>st.d+t*dir
  const start=st.d-84,end=st.d+84,floor=f-underpassDrop
  b.sweep('cement',start,end,[[lo,-5.12],[hi,-5.12]],concrete,2)
  b.sweep('granite',start,end,[[lo,floor],[hi,floor]],0xd0cfca,2)
  for(const d of [start,end])b.box('cement',d,c,-3.24,hi-lo,3.76,.13,concrete)
  for(const s of [-1,1]){
    const wall=s<0?lo:hi
    const west=s*side<0
    // OSM nodes 3396415966–69. No. 4 is set back onto the model sidewalk
    // because its map point falls inside the model carriageway.
    const near=west?-45.4:-44.1,far=west?59.9:65.1
    const wing=(t:number,x:number,run:number)=>{
      const d=at(t),w=Math.abs(x-wall)+1.5,mid=wall+s*w/2
      b.box('cement',d,mid,(floor-5.12)/2,w,5.12+floor,3.6,concrete)
      b.box('base',d,mid,-1.45,w+.25,.18,3.87,frame)
      b.box('lamp',d,mid,-1.56,1.22,.04,.21,0xfff6de)
      b.box('cement',d,wall+s*w,-3.24,.16,3.76,3.6,concrete)
      for(const j of [-1,1]){
        const a=d+j*1.76
        const l=j===-run?w-2.94:w,u=wall+s*l/2
        b.box('cement',a,u,-4.42,l,1.4,.12,concrete)
        b.box('steel',a,u,-2.84,l,1.76,.08,glass)
        b.box('base',a,u,-1.66,l,.60,.12,frame)
        if(j===-run)continue
        for(let k=1;k<w;k++)b.box('base',a,wall+s*k,-2.84,.075,1.76,.13,frame)
      }
      const column=railFoot(b.course,d,x,-10.97,1,1)
      if(column<-5.12)b.box('column',d,x,(column-5.12)/2,1,-5.12-column,1,concrete)
    }
    const first=near-12,second=far+12
    for(const [a,z] of [[-84,-80.8],[-77.2,first-1.8],[first+1.8,second-1.8],[second+1.8,84]]){
      const left=Math.min(at(a),at(z)),right=Math.max(at(a),at(z))
      b.sweep('cement',left,right,[[wall,-5.12],[wall,-3.72]],concrete,2)
      b.sweep('steel',left,right,[[wall,-3.72],[wall,-1.99]],glass)
      b.sweep('base',left,right,[[wall,-1.99],[wall,-1.36]],frame)
      const count=Math.ceil((z-a)/2)
      for(let i=0;i<=count;i++)b.box('base',left+(right-left)*i/count,wall,-2.855,.096,1.73,.097,frame)
    }
    const x1=c+side*(west?-19:21.5),x2=c+side*(west?-21:19.25)
    wing(first,x1,-dir)
    wing(second,x2,dir)
    stairs(b,labels,at(near),x1,-dir,floor,west?2:5)
    stairs(b,labels,at(far),x2,dir,floor,west?3:4)
    b.box('tile',st.d,c+s*3.5,(floor-1.36)/2,.14,-1.36-floor,59,0xc4d2ce)
    for(let i=-3;i<=3;i++){
      const d=at(i*8.5)
      b.box('steel',d,c+s*3.41,floor+1.12,.01,2.24,1.16,0x6b7679)
      b.box('base',d,c+s*3.39,floor+1.6,.04,.42,.5,glass)
    }
    // One of the gate passages on either side of the centre columns.
    const lane=c+s*2.3
    b.sweep('paint',st.d-75,st.d+75,[[lane-.14,floor+.012],[lane+.14,floor+.012]],0xe3ac43)
    for(const t of [-31,31]){
      const d=at(t)
      b.box('base',d,lane,-2.15,1.98,.5,.16,0x393e42)
      b.face(labels.exit,d+dir*.084,lane,-2.15,1.93,.472,dir>0?PI:0)
      b.face(labels.exterior,d-dir*.084,lane,-2.15,1.88,.269,dir>0?0:PI)
      for(const j of [-1,1])b.pole('steel',d,lane+j*.72,-1.69,.027,.48,metal)
    }
    for(let i=-9;i<=9;i++)b.box('lamp',at(8.5*i),c+s*1.93,-1.65,.23,.085,2.6,0xfff5df)
  }
  for(let i=-9;i<=9;i++){
    const d=at(8.5*i)
    b.pole('column',d,c,(floor-1.56)/2,.44,-1.56-floor,concrete)
    b.pole('steel',d,c,floor+.143,.455,.286,0x5b6262)
    b.pole('paint',d,c,floor+1.73,.444,.165,0x287859)
  }
  for(const t of [-56,70.5]){
    for(let i=-5;i<=5;i++){
      const x=c+i*.92
      b.box('steel',at(t),x,floor+.455,.23,.91,1.34,0xafb2ae)
      b.box('rubber',at(t),x,floor+.92,.24,.085,1.35,0x374148)
      b.box('light',at(t),x,floor+.971,.145,.021,.23,0x41a780)
    }
  }
}

// LERK, Wikimedia Commons, Seoul-metro-Dangsan-station-entrance-
// 4-20181121-090356.jpg and 5-20181121-090530.jpg. No. 4 has bike
// channels and a curved canopy. The opposite stair widths are estimates.
function stairs(b:Batch,labels:Signs,d:number,x:number,run:number,floor:number,n:number){
  const at=(u:number)=>d+u*run
  // Raised pavement beside No. 4 sits above the ground mesh. The
  // kerb adjustment is estimated from the rendered footway.
  const ground=Math.min(floor-2,railFoot(b.course,d,x,-10.97)+.84+(n===4?1.13:0))
  const count=32,rise=(floor-ground)/count,step=10.2/count
  const y=(u:number)=>ground+(floor-ground)*u/10.2
  const cream=0xe5dfd0
  b.box('cement',at(-.73),x,ground-.74,3.1,1.48,1.5,0x989890)
  b.box('paint',at(-.38),x,ground+.014,2.47,.028,.47,0xf0c64c)
  for(let i=0;i<count;i++){
    const u=(i+.5)*step,h=ground+(i+1)*rise
    b.box('granite',at(u),x,h-.15,2.65,.3,step+.002,0xaeadaa)
    b.box('steel',at(u-.117),x,h+.004,2.15,.008,.046,metal)
  }
  const bar=(m:string,offset:number,h:number,r:number,color:number,width=0)=>
    b.rod(m,b.coord(d,x+offset,ground+h),b.coord(at(10.2),x+offset,floor+h),r,color,width)
  bar('cement',0,-.29,.14,concrete,2.67)
  for(const j of [-1,1]){
    b.box('cement',d,x+j*1.35,ground+.42,.158,1.35,.244,concrete)
    bar('cement',1.35*j,.31,.67,concrete,.155)
    bar('steel',1.35*j,1.06,.055,metal,.17)
    bar('steel',1.2*j,.84,.039,metal)
    if(n===4)bar('steel',1.16*j,.228,.036,metal,.152)
    for(const u of [0,5.1,10.2]){
      const h=n===4?1.94:floor+1.89-y(u)
      b.pole('steel',at(u),x+j*1.36,y(u)+1+h/2,.054,h,metal)
    }
  }
  if(n===4){
    const point=(u:number,i:number)=>b.coord(at(u),x+i*.4,y(u)+3.18-.0225*i*i)
    for(let i=-4;i<4;i++){
      b.quad('base',point(0,i),point(10.2,i),point(10.2,i+1),point(0,i+1),cream)
      b.rod('base',point(0,i),point(0,i+1),.046,cream,.085)
      if(i%2===0)bar('base',i*.4,3.18-.0225*i*i,.022,0xcac7b9,.041)
    }
    bar('base',1.6,2.82,.022,0xcac7b9,.041)
  }else b.box('base',at(5.1),x,floor+2.89,3.17,.18,10.2,cream)
  const face=run>0?0:PI,h=ground+2.67
  b.box('rubber',d,x,h,3.05,.392,.18,0x342f31)
  b.face(labels.exterior,at(-.094),x,h,2.52,.36,face)
  // Exit numbers, always on the street viewer's right.
  const right=run*b.course.layoutSign(d),digit=x+right*1.386
  const stroke=(u:number,v:number,w:number,height:number)=>
    b.box('paint',at(-.097),digit+right*u,h+v,w,height,.009,0xf7bd34)
  stroke(0,0,.129,.023)
  if(n!==4)for(const v of [-.104,.104])stroke(0,v,.129,.023)
  if(n!==3)stroke(-.055,n===2?-.052:.052,.023,.109)
  if(n!==5)stroke(.055,.052,.023,.109)
  if(n!==2)stroke(.055,-.052,.023,.109)
  const lamp=x-run*1.33
  b.pole('steel',at(-.46),lamp,ground+1.9,.047,3.8,metal)
  b.box('steel',at(-.46),lamp-run*.33,ground+3.8,.72,.08,.08,metal)
  b.pole('lamp',at(-.46),lamp-run*.64,ground+3.65,.15,.245,0xf7f3df)
}
