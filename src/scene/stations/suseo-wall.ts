import {HALF,tint,type Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'

const pale=0xc5cade,sky=0x9cc2d8,blue=0x5f9dc6,navy=0x2c5d92
/** Courses under the boards: height of the middle, width, colour. */
const courses:[number,number,number][]=[[1.48,.18,pale],[1.3,.18,sky],[.98,.18,blue],[.62,.18,navy]]
/** Where the courses under a board end and the next set begins, to the right of it. */
const turn=1.2

/** Blue courses of Suseo. To the right of every board they end square, and two
 * quarter circles come down to the next set, one tile lower (photographs 945,
 * 3525 and 25888). Radii are estimates. `s` points from the wall to the tracks. */
export function suseoBay(b:Batch,d:number,x:number,s:number,f:number,a:number,z:number){
  const out=x+s*.018
  const run=(from:number,to:number,low:number,high:number,color:number)=>{
    const p=d+s*from,q=d+s*to,lo=Math.max(a,Math.min(p,q)),hi=Math.min(z,Math.max(p,q))
    if(hi-lo>.02)b.sweep('wall-square',lo,hi,[[out,f+low],[out,f+high]],tint(color,1.5),finishPitch['wall-square'])
  }
  for(const [h,wide,color] of courses){
    run(-8,turn,h-wide/2,h+wide/2,color)
    run(turn,8,h-wide/2-.1,h+wide/2-.1,color)
  }
  const middle=1.47
  if(Math.min(d,d+s*(turn+1.1))<a||Math.max(d,d+s*(turn+1.1))>z)return
  for(const [r,color] of [[1.03,sky],[.67,blue]])for(let i=0;i<8;i++){
    const p=(t:number,q:number)=>b.coord(d+s*(turn+Math.sin(t*HALF)*q),out,f+middle+Math.cos(t*HALF)*q)
    const [t,v]=[i/8,(i+1)/8]
    b.quad('paint',p(t,r-.17),p(v,r-.17),p(v,r),p(t,r),tint(color,1.7))
  }
}
