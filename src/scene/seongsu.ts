import {Vector3} from 'three'
import type {Batch} from './geometry.ts'
import type {Junction,Yard} from '../seoul/seongsu.ts'
import {vergeLand} from './verge.ts'

// Use world sections, not offsets on the player track: beyond the flyunder
// the adjacent formation turns through almost a right angle.
export function junctionTracks(b:Batch,junction:Junction|Yard,a:number,z:number){
  const {start,sign,rows}=junction
  const yard='links' in junction
  // The shuttle terminates at 211: its final cell owns the whole yard,
  // not the extrapolated player tangent beyond the stop.
  if(yard&&junction.branch){
    if(start<a||start>=z)return
    a=-Infinity;z=Infinity
  }
  const land=vergeLand.get(b.course)
  for(let k=0;k<4;k++){
    const outside=(k<2?-1:1)*(yard?-1:1)
    const last=yard&&(k===0||k===3)?junction.buffers:rows.length-1
    const section=(i:number)=>{
      const [x,y,v,roll]=rows[i][k]
      const p=rows[Math.max(0,i-1)][k],q=rows[Math.min(last,i+1)][k]
      const right=new Vector3(p[2]-q[2],0,q[0]-p[0]).normalize()
      return (r:number,h:number)=>{
        const offset=r*Math.cos(roll)-h*Math.sin(roll)
        return new Vector3(x+right.x*offset,y+h*Math.cos(roll)+r*Math.sin(roll),v+right.z*offset)
      }
    }
    for(let i=0;i<last;i++){
      const extension=yard&&i>=junction.buffers
      const outer=extension?k===1||k===2:k===0||k===3
      const d=start+sign*i*5
      // A cell owns an entire bay by midpoint, including at a loop seam.
      if(d+sign*2.5<a||d+sign*2.5>=z)continue
      const p=section(i),q=section(i+1)
      const strip=(material:string,x:number,y:number,u:number,v:number,color:number)=>
        b.quad(material,p(x,y),q(x,y),q(u,v),p(u,v),color)
      if(yard&&k===(extension?1:0)){
        const opposite=(j:number,h:number)=>{
          const [x,y,z]=rows[j][extension?2:3]
          return new Vector3(x,y+h,z)
        }
        for(const h of [-.45,-1.53])b.quad('cement',p(0,h),q(0,h),opposite(i+1,h),opposite(i,h),0x928f85)
      }
      if(!yard||outer){
        const inner=yard?0:-2.45*outside
        strip('cement',inner,-.45,2.45*outside,-.45,0xb5afa0)
        strip('cement',2.45*outside,-1.53,inner,-1.53,0x817e76)
      }
      strip('stone',-1.76,-.29,1.76,-.29,0xb1a698)
      for(const s of [-1,1]){
        if(!yard||outer&&s===outside)strip('cement',s*2.45,-.45,s*2.45,-1.53,0x99978e)
        const r=s*.751
        strip('rail-web',r,-.15,r,-.025,0x754a32)
        strip('chrome',r-.034,0,r+.034,0,0xd9cec0)
      }
      const n=Math.round(p(0,0).distanceTo(q(0,0))/.625)
      for(let j=0;j<n;j++){
        const tie=(r:number)=>p(r,-.22).lerp(q(r,-.22),j/n)
        b.rod('sleeper',tie(-1.24),tie(1.24),.07,0x938c81,.24)
      }
      for(const h of [5.5,6.26])b.rod('steel',p(0,h),q(0,h),.018,0x70523d)
      b.rod('steel',p(0,5.5),p(0,6.26),.015,0x70523d)
      if(yard&&!outer)continue
      if(yard&&i===junction.buffers-1){
        for(const s of [-1,1])b.rod('steel',p(s*.75,0),p(s*.75,1),.1,0x454746)
        b.rod('paint',p(-1.25,1),p(1.25,1),.17,0xe7e2db,.24)
        for(const r of [-1,0,1])b.rod('paint',p(r-.2,1),p(r+.2,1),.18,0xaa3029,.25)
      }
      const edge=outside*2.32
      strip('cement',edge,-.45,edge,.25,0x98968b)
      b.rod('steel',p(edge,.93),q(edge,.93),.04,0x707571)
      b.rod('steel',p(edge,.24),p(edge,.93),.04,0x707571)
      if(i%6!==0)continue
      b.rod('steel',p(edge,-.4),p(edge,6.7),.118,0x878885)
      b.rod('steel',p(edge,6.5),p(0,6.5),.091,0x878885)
      if(yard&&k<2){
        const [x,y,v]=rows[i][extension?2:3]
        b.rod('steel',p(edge,6.65),new Vector3(x,y+6.65,v),.13,0x878885)
      }
      b.rod('steel',p(0,6.5),p(0,6.26),.058,0x454341)
      // A clear span over the curved road; no pier through its wire.
      if(!yard&&(k===1||k===2)&&i>=54&&i<=66)continue
      const cap=p(0,-1.85),foot=cap.clone()
      foot.y=(land?.ground?.(cap.x,cap.z)??b.course.surfaceLevel(d))-1
      b.rod('cement',cap,foot,.86,0x97958e)
      b.rod('cement',p(-2.32,-1.9),p(2.32,-1.9),.48,0xada99f,2)
      if(yard&&k<2){
        const [x,y,v]=rows[i][extension?2:3]
        b.rod('cement',p(0,-1.9),new Vector3(x,y-1.9,v),.48,0xada99f,2)
      }
    }
  }
  if(yard)for(const {i,path} of junction.links)for(let j=1;j<path.length;j++){
    const d=start+sign*5*(i+j-.5)
    if(d<a||d>=z)continue
    const p=new Vector3().fromArray(path[j-1]),q=new Vector3().fromArray(path[j])
    const normal=q.clone().sub(p).cross(new Vector3(0,1,0)).normalize()
    for(let n=0;n<8;n++){
      const tie=p.clone().lerp(q,n/8)
      tie.y-=.22
      b.rod('sleeper',tie.clone().addScaledVector(normal,-1.24),tie.addScaledVector(normal,1.24),.07,0x938c81,.24)
    }
    for(const r of [-.751,.751]){
      const u=p.clone().addScaledVector(normal,r),v=q.clone().addScaledVector(normal,r)
      u.y-=.07;v.y-=.07
      b.rod('rail-web',u,v,.07,0x76543c,.055)
      u.y+=.06;v.y+=.06
      b.rod('chrome',u,v,.012,0xcdc6b9,.067)
    }
    p.y+=5.5;q.y+=5.5
    b.rod('steel',p,q,.018,0x70523d)
  }
}
