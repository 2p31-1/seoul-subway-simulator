import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {creeper} from '../verge.ts'

// Baegun lies in a cutting between its hall and the bore towards Dongam. From
// the road above (#25516, looking to the hall) a tall concrete wall under
// ivy closes the left-hand side for a train to Incheon, and a bank with a
// fence of pale green tubes the other. The platform photos (#4323, #4324) show ivy
// and a hedge over the screen doors. Heights and distances are estimates.
const from=-37,to=112
/** `mid` is the middle of the four tracks and `out` the distance from there to the
 *  walls. */
export function baegunCutting(b:Batch,st:Platform,mid:(d:number)=>number,out:number){
  const c=b.course,p=st.d+c.dir*from,q=st.d+c.dir*to,a=Math.min(p,q),z=Math.max(p,q)
  if(typeof document!=='undefined')creeper(b)
  // Both sides come down over the last metres instead of ending in a cliff.
  const ease=(d:number)=>Math.min(1,Math.max(.12,Math.min(d-a,z-d)/9))
  const rise=(d:number,_:number,y:number)=>y<=-.6?y:-.6+(y+.6)*ease(d)
  for(const s of [-1,1]){
    const axis=(d:number)=>mid(d)+s*out
    const sweep=(key:string,points:[number,number][],color:number,tile=2.4)=>{
      const line=points.map(([x,y])=>[s*x,y] as [number,number])
      b.sweep(key,a,z,s>0?line:line.reverse(),color,tile,3,axis,undefined,false,undefined,st.d,rise)
    }
    if(s*c.dir<0){
      sweep('cement',[[0,-1.2],[.16,6]],0xa7a49b)
      // The ivy thins out towards the foot of the wall.
      sweep('creeper',[[-.05,1.5],[-.02,2.7],[.02,5.7],[.1,6.25]],0xb9c69a,3)
      sweep('creeper',[[.1,6.25],[.35,7],[1,7.2],[1.5,6.6],[1.6,-1.7]],0x9fb083,3)
    }else{
      sweep('cement',[[0,-1.2],[.04,.35],[.3,.35]],0xa7a49b)
      sweep('creeper',[[.3,.35],[1.1,1.5],[2.3,3.1],[3.1,4.1],[3.9,4.3]],0xb9c69a,3)
      sweep('cement',[[3.9,4.3],[4.2,4.3],[4.2,-1.7]],0xb3b0a7)
      // Tubes bent outwards at the top.
      for(let d=a+9;d<z-9;d+=.34)b.rod('paint',b.coord(d,axis(d)+s*4.05,4.3),b.coord(d,axis(d)+s*4.05,5.75),.028,0x79c9ae,.05)
      for(const [x,y] of [[4.05,4.5],[4.05,5.3],[4.05,5.78],[4.28,5.68]])b.sweep('paint',a+9,z-9,
        [[s*x-.045,y-.045],[s*x-.045,y+.045],[s*x+.045,y+.045],[s*x+.045,y-.045],[s*x-.045,y-.045]],0x79c9ae,1,4,axis)
    }
  }
}
