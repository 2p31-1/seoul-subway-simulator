import {Vector3} from 'three'
import type {Batch} from './geometry.ts'

// Keep the mapped footprint fixed in the world across all six running tracks.
// u increases west towards Daebang, v north towards the river.
function site(b:Batch,x:number,y:number,z:number,yaw:number){
  const c=Math.cos(yaw),s=Math.sin(yaw)
  const at=(u:number,h:number,v:number)=>new Vector3(x-c*u-s*v,y+h,z+s*u-c*v)
  function box(key:string,u:number,h:number,v:number,w:number,height:number,depth:number,color:number){
    b.block(key,x-c*u-s*v,y+h,z+s*u-c*v,w,height,depth,color,yaw)
  }
  return {box,at}
}

// The building itself is streamed by cityscape.ts. Only the adjacent
// railway boundary, stores apron and playing fields belong to track batches.
export function noryangjinMarket(b:Batch,a:number,z:number){
  const c=b.course,h=c.track.han
  if(!h)return
  if(z<h.noryangjin-460||a>h.noryangjin+460)return
  const owns=(n:number)=>a<=h.noryangjin+n*c.dir&&h.noryangjin+n*c.dir<z
  const rail=c.frame(h.noryangjin).y
  const yaw=Math.atan2(.13045,.99145)
  const {box,at}=site(b,-3233,rail,5751,yaw)
  // The old market occupied the sports grounds. Leave the stairs of the
  // station footbridge outside the railway fence, on the field side.
  // Wall limits and heights estimated from the baseball ground photograph.
  // https://sjhitec.co.kr/galleryboard/?bmode=view&idx=6644056
  for(let n=-258;n<162;n+=6){
    if(!owns(n+3))continue
    const top=n< -112?1.72:1.46
    box('cement',n+3,top-6,57,6,12,.37,n%18?0xb7afa1:0xaea89a)
    box('base',n+3,top,57,6,.16,.54,0xaca69b)
    box('cement',n,top-2.35,56.82,.24,4.92,.34,0x969287)
    box('base',n+3,top-.48,56.79,6,.046,.078,0x908a80)
    // Support the rail and sleeper stacks on the level yard shoulder.
    if(n>=-234&&n< -132)box('base',n+3,-6.52,40.5,6,12,33,0x928570)
  }
  // At the new market the solid wall gives way to an open fence.
  const v=(u:number)=>57-10*Math.min(1,(u-162)/36)
  for(let n=162;n<450;n+=6){
    if(!owns(n+3))continue
    box('steel',n,.61,v(n),.12,1.86,.12,0x848987)
    for(const height of [.18,.83,1.48])
      b.rod('base',at(n,height,v(n)),at(n+6,height,v(n+6)),.036,0x78817c,.068)
    const delta=v(n+6)-v(n),p=at(n+3,-6,v(n+3))
    b.block('cement',p.x,p.y,p.z,Math.hypot(6,delta),12,.34,0xada99b,yaw-Math.atan2(delta,6))
  }
  // OSM 688383917: tall black ball-stop poles along the diamond.
  if(owns(-172)){
    box('base',-171,-7.99,101,96,12,72,0x477446)
    box('base',-146,-1.97,88,33,.075,33,0xa55448)
    box('base',-146,-1.91,88,26,.055,26,0x4c7e4a)
    const posts=[[-221,65],[-201,66],[-181,68],[-161,69],[-141,70],[-122,74],
      [-117,89],[-120,109],[-130,131],[-142,157],[-165,159],[-187,161],[-208,141],[-224,114],[-223,89]]
    for(let j=0;j<posts.length;j++){
      const [u,v]=posts[j],[w,r]=posts[(j+1)%posts.length]
      const high=j<8?18:14,next=j+1<8||j===posts.length-1?18:14
      box('base',u,high/2-2,v,.26,high+4,.26,0x34383a)
      for(const t of [1,.77,.49,.2])
        b.rod('base',at(u,t*high,v),at(w,t*next,r),.025,0x3a4144,.05)
      if(j===1||j===4||j===8||j===12){
        box('steel',u,high,v,3,1.46,.31,0x686b6a)
        for(const dx of [-1,0,1])box('light',u+dx,high,v+.19,.74,1.09,.09,0xb8c9cf)
      }
    }
  }
  // OSM 606419989: the adjacent 105 x 67 m football pitch.
  if(owns(0)){
    const turf=site(b,-3246,22.5,5629,Math.atan2(20.4,102.7)).box
    turf('base',0,-5,0,112,10,74,0xa85c53)
    for(let i=0;i<14;i++)turf('base',7.5*(i-6.5),.035,0,7.5,.07,67,i%2?0x437243:0x508549)
    for(const side of [-1,1]){
      turf('base',0,.09,33*side,104,.04,.15,0xe2e2d7)
      turf('base',52*side,.09,0,.15,.04,66,0xe2e2d7)
    }
    turf('base',0,.09,0,.15,.04,66,0xe2e2d7)
  }
}
