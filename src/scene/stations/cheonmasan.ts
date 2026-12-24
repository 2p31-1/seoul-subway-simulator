import type {Batch,ProfilePoint} from '../geometry.ts'

// Cheonmasan platforms (636, 3644, 4608, 32190, 33729): a white panelled wall
// with bays of tall windows, a flat panelled ceiling and round pipes between
// them. The bay spacing and all dimensions are estimates in metres.
const bay=24.6,long=7.2,skew=1.1,sill=1.12

/** Window bays between a and z, clear of the stairs. */
export function windowBays(a:number,z:number,middle:number,access:number){
  const out:[number,number][]=[]
  for(let k=Math.ceil((a+long-middle)/bay-.5);middle+(k+.5)*bay<z-long;k++){
    const d=middle+(k+.5)*bay
    if(Math.abs(d-access)>13)out.push([d-long/2,d+long/2])
  }
  return out
}

/** The wall at `x`. `s` points away from the platform. */
export function cheonmasanWall(b:Batch,a:number,z:number,x:number,s:number,f:number,roof:number,color:number,bays:[number,number][]){
  const inner=x-s*.136,low=f+sill,joint=0x85898c
  b.sweep('base',a,z,[[x,-1.3],[x,low],[inner,low],[inner,f]],color)
  b.sweep('base',a,z,[[inner-s*.012,f+.13],[inner-s*.012,f+.004]],0x77736f)
  const edges=[a,...bays.flat(),z]
  for(let i=0;i<edges.length;i+=2){
    const u=edges[i],v=edges[i+1]
    b.sweep('base',u,v,[[x,low],[x,roof],[inner,roof],[inner,low]],color)
    for(let y=f+1.47;y<roof;y+=.67)b.sweep('steel',u,v,[[inner-s*.008,y],[inner-s*.008,y+.016]],joint)
  }
  for(const y of [.13,.8])b.sweep('steel',a,z,[[inner-s*.008,f+y],[inner-s*.008,f+y+.016]],joint)
  for(let d=a;d<z;d+=1.48){
    const open=bays.some(([u,v])=>d>u-.02&&d<v+.02),top=open?low:roof
    b.box('steel',d,inner,(top+f)/2,.022,top-f,.016,joint)
  }
  const m=(x+inner)/2
  for(const [u,v] of bays){
    b.sweep('glass',u,v,[[m,low],[m,roof]],0x8fb7ac)
    b.sweep('paint',u,v,[[inner-s*.02,low-.03],[inner-s*.02,low+.05],[x,low+.05]],0xd9dcda)
    // The first pane leans; the white panel beside it fills the triangle.
    const p=(d:number,y:number)=>b.coord(d,inner,y)
    b.quad('base',p(u,low),p(u+skew,low),p(u,roof),p(u,roof),color)
    b.rod('paint',p(u+skew,low),p(u,roof),.09,0xd9dcda)
    for(let j=1;j<=4;j++)b.box('paint',u+skew+(v-u-skew)*j/4-.05,m,(low+roof)/2,.15,roof-low,.09,0xd9dcda)
  }
}

/** Flat white panels under the canopy, a little higher over the track. */
export function cheonmasanCeiling(b:Batch,a:number,z:number,left:number,right:number,roof:number,color:number,origin:number){
  const line:ProfilePoint[]=[[right,roof-.012],[left,roof-.012]]
  b.sweep('base',a,z,line,color,1,3.2,undefined,()=>2.1)
  const n=Math.round((right-left)/1.15),joint=0x7c8084
  for(let j=1;j<n;j++){
    const x=left+(right-left)*j/n
    b.sweep('base',a,z,[[x+.011,roof-.018],[x-.011,roof-.018]],joint)
  }
  for(let k=Math.ceil((a-origin)/2.4);origin+k*2.4<z;k++){
    const d=origin+k*2.4
    if(d>a+.02&&d<z-.02)b.sweep('base',d-.011,d+.011,[[right,roof-.018],[left,roof-.018]],joint)
  }
}

/** One pipe from the wall up to the ceiling with a plate at each end. */
export function cheonmasanBrace(b:Batch,d:number,x:number,s:number,h:number){
  const wall=x-s*.16,out=x-s*1.36,low=h-1.36
  b.rod('paint',b.coord(d,wall,low),b.coord(d,out,h-.05),.13,0xd4d8da)
  b.box('steel',d,wall,low-.02,.05,.5,.34,0xc3c8ca)
  b.box('steel',d,out,h-.04,.46,.04,.34,0xc3c8ca)
}
