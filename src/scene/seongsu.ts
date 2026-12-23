import {Vector3} from 'three'
import {random,type Batch} from './geometry.ts'
import {tree} from './seoul-facades.ts'
import type {Course} from '../course.ts'
import {seongsuCell,yardCell,type Junction,type Yard} from '../seoul/seongsu.ts'
import {barrier,barriers,vergeLand} from './verge.ts'
import {sections} from '../seoul/noise.ts'
import {smoothstep} from '../lines.ts'

// The four roads at Seongsu lie on their own deck, so the ordinary edge of
// the viaduct never reaches its screens. Front views between Ttukseom and
// Konkuk (gPu-4oOsXZc, 66 s and 90 s; 8NF0WlI, 1845 s and 1935 s) show them
// outside all tracks first and against the main pair once a branch has
// dropped below its deck.
function screenLine(b:Batch,junction:Junction|Yard,side:number){
  const c=b.course,{start,sign,rows}=junction,yard='links' in junction
  const lateral=(k:number,i:number)=>{
    const p=c.frame(start+sign*i*5),[x,,z]=rows[i][k]
    return ((z-p.z)*p.dx-(x-p.x)*p.dz)*c.layoutSign(start+sign*i*5)
  }
  const branch=side*lateral(0,0)>0?0:3,main=side*lateral(1,0)>side*lateral(2,0)?1:2
  let split=rows.length-1
  if(!yard)for(let i=0;i<rows.length;i++)
    if(rows[i][branch][1]<rows[i][main][1]-1){split=i;break}
  // The branch train still passes close by on its ramp, so the screen of
  // the mains stands nearer to them until the branch is underneath.
  const inset=(d:number)=>yard?0:.86*(1-smoothstep(60,72,(d-start)*sign/5))
  const at=(k:number)=>(d:number)=>{
    const u=Math.max(0,Math.min(rows.length-1.001,(d-start)*sign/5)),i=Math.floor(u),t=u-i
    const base=(n:number)=>rows[n][k][1]-c.frame(start+sign*n*5).y
    return [lateral(k,i)*(1-t)+lateral(k,i+1)*t,base(i)*(1-t)+base(i+1)*t]
  }
  return {branch,main,split,at,inset}
}
function junctionScreens(b:Batch,junction:Junction|Yard,a:number,z:number){
  const {start,sign,rows}=junction,end=start+sign*(rows.length-1)*5
  const lo=Math.max(a,Math.min(start,end)),hi=Math.min(z,Math.max(start,end))
  if(hi<=lo)return
  for(const side of [-1,1]){
    const line=screenLine(b,junction,side),cut=start+sign*line.split*5
    for(const run of barriers(b.course,lo,hi)){
      if(run.side&&run.side!==side)continue
      const offset=side*sections[run.style].setback
      for(const [k,p,q] of [[line.branch,start,cut],[line.main,cut,end]]){
        const from=Math.max(run.a,Math.min(p,q)),to=Math.min(run.z,Math.max(p,q)),at=line.at(k)
        if(to-from>.01)barrier(b,{...run,a:from,z:to},side,()=>0,{x:d=>at(d)[0]+offset-(k===line.main?side*line.inset(d):0),lift:d=>at(d)[1],deep:k===line.main?.55:1.58})
      }
    }
  }
}

/** Whether a pier stands under track `k` at row `i`. */
function stands(junction:Junction|Yard,k:number,i:number){
  if(i%6!==0)return false
  if('links' in junction)return i>=junction.buffers?k===1||k===2:k===0||k===3
  // A clear span over the curved road; no pier through its wire.
  return !((k===1||k===2)&&i>=54&&i<=66)
}
/** Feet of the piers between two distances along the course. */
export function junctionPiers(c:Course,a:number,z:number){
  const out:[x:number,z:number][]=[]
  for(const junction of [seongsuCell(c,a,z),yardCell(c,a,z)])if(junction)
    for(let i=0;i<junction.rows.length-1;i++)for(let k=0;k<4;k++)
      if(stands(junction,k,i))out.push([junction.rows[i][k][0],junction.rows[i][k][2]])
  return out
}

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
  const screened=[-1,1].map(side=>junction.branch?undefined:screenLine(b,junction,side))
  if(!junction.branch)junctionScreens(b,junction,a,z)
  // The first west junction bay is present once even on the short shuttle stub.
  const bay=start+sign*2.5
  if(!yard&&a<=bay&&bay<z&&land?.ground)seongsuStreet(b,land.ground.bind(land))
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
      // The deck carries on to the foot of the screen in place of a railing.
      if(screened.some(s=>s&&k===(i<s.split?s.branch:s.main)&&barriers(b.course,d,d+.1).length))
        strip('cement',2.45*outside,-.46,3.5*outside,-.46,0xa8a398)
      else{
        strip('cement',edge,-.45,edge,.25,0x98968b)
        b.rod('steel',p(edge,.93),q(edge,.93),.04,0x707571)
        b.rod('steel',p(edge,.24),p(edge,.93),.04,0x707571)
      }
      if(i%6!==0)continue
      b.rod('steel',p(edge,-.4),p(edge,6.7),.118,0x878885)
      b.rod('steel',p(edge,6.5),p(0,6.5),.091,0x878885)
      if(yard&&k<2){
        const [x,y,v]=rows[i][extension?2:3]
        b.rod('steel',p(edge,6.65),new Vector3(x,y+6.65,v),.13,0x878885)
      }
      b.rod('steel',p(0,6.5),p(0,6.26),.058,0x454341)
      if(!stands(junction,k,i))continue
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

// Seongsu, north shopping arcade and the opposite open colonnade.
// https://data.si.re.kr/photo/06P01706Dd30000 and /photo/05P02403Dd3000
// South pavement and piers: youtube.com/watch?v=B_aemPKmk_0&t=765s
// Estimated dimensions. One fixed Achasan-ro axis for all four approaches.
// u increases towards Konkuk, v south. Stop short of Seongsui-ro and exit 2.
function seongsuStreet(b:Batch,ground:(x:number,z:number)=>number){
  const c=Math.cos(.365),s=Math.sin(.365)
  const point=(u:number,y:number,v:number)=>new Vector3(6904+c*u-s*v,y,2379+s*u+c*v)
  const box=(mat:string,u:number,y:number,v:number,w:number,h:number,l:number,color:number)=>{
    const p=point(u,y,v)
    b.block(mat,p.x,y,p.z,w,h,l,color,-.365)
  }
  const plaza=(u:number,v:number)=>{
    const p=point(u,0,v)
    return ground(p.x,p.z)+.22
  }
  const north=plaza(0,-19),south=plaza(0,16),soffit=24.7-4.93
  const frame=0xb6b3a9,dark=0x20282c
  const paving=(a:number,z:number,y:number,v:number,w:number)=>{
    box('cement',(a+z)/2,y-.39,(v+w)/2,z-a,.74,w-v,0xb4afa6)
    b.quad('granite',point(a,y,v),point(a,y,w),point(z,y,w),point(z,y,v),0xbdbab1,1.94)
  }
  paving(-40,40,north,-23.48,-13.27)
  box('cement',0,soffit,-14.63,78,.46,7.52,frame)
  for(let i=0;i<8;i++){
    const u=9.6*(i-3.5),y=north
    // Brick infill and recessed, paired windows between shallow concrete arches.
    box('base',u,(soffit+y)/2,-15.48,9.6,soffit-y,4.64,0xa65e3d)
    box('cement',u-4.8,soffit-1.52,-17.58,1.16,3.1,.88,frame)
    for(let j=-3;j<3;j++){
      const arch=(n:number,h:number)=>point(u+n*1.42,soffit-h*(.49+.058*n*n),-18.01)
      b.quad('cement',arch(j,0),arch(j+1,0),arch(j+1,1),arch(j,1),frame)
    }
    for(const k of [-1,1]){
      const x=u+k*2.4
      box('base',x,soffit-1.68,-17.84,3.02,1.12,.12,0xc5b8a2)
      box('steel',x,soffit-1.68,-17.915,2.87,.99,.05,0x42504f)
      for(const h of [-.72,0,.72])box('base',x+h,soffit-1.68,-17.95,.045,.99,.05,0xa19c8f)
    }
    if(i%3===0)box('base',u+1.62,soffit-2.49,-18.03,.84,.47,.42,0xbab9ad)
    // Bronze fins above the dark shop frames, red fabric with a pale edge.
    box('base',u,y+2.56,-17.95,9.6,5.12,.36,dark)
    for(let j=-5;j<5;j++)box('steel',u+j*.96,y+4.18,-18.18,.054,1.86,.16,0x987750)
    const warm=i===2||i===5
    box('steel',u,y+1.27,-18.16,8.3,2.46,.09,warm?0xcc945a:0x384043)
    for(let j=-4;j<=4;j++)box('base',u+j*1.03,y+1.27,-18.24,.083,2.54,.12,dark)
    if(i===0)continue
    const sail=(k:number,h:number)=>point(u+4.18*k,y+2.85-.26*h,-18.08-1.2*h)
    b.quad('paint',sail(-1,0),sail(1,0),sail(1,1),sail(-1,1),0xe5dfcf)
    box('paint',u,y+2.5,-19.28,8.36,.2,.065,0xb21f2d)
  }
  box('cement',38.4,soffit-1.52,-17.58,1.16,3.1,.88,frame)
  // South side remains open to traffic. The existing viaduct supplies the piers.
  paving(-54,32,south,12.5,20.1)
  box('paint',-11,south+.012,16.85,86,.024,.31,0xe1b747)
  const rng=random(21104)
  for(const u of [-31,-15,1,17,33,-6,26]){
    const brick=u===-6||u===26,y=brick?south:north,v=brick?18.64:-20.95
    const tint=brick?0x965743:0xb3ab99
    box('granite',u,y+.29,v,5.78,.58,1.94,tint)
    box('granite',u,y+.59,v,5.96,.09,2.07,tint)
    box('base',u,y+.64,v,5.53,.04,1.62,0x5a4b3c)
    if(!brick){
      box('granite',u+1.76,y+.18,v-1.56,2.24,.36,1.15,tint)
      box('base',u+1.76,y+.38,v-1.56,2.03,.04,1.01,0x5a4b3c)
    }
    if(!b.kit.has('Seoul foliage'))continue
    if(!brick)for(const d of [1.2,2.24]){
      const p=point(u+d,y+.4,v-1.56)
      tree(b,p.x,p.y,p.z,.93,rng,1.69,true)
    }
    for(const d of [-2,-1,0,1,2]){
      const p=point(u+d,y+.65,v)
      tree(b,p.x,p.y,p.z,1.08,rng,1.64,true)
    }
    for(const d of [-1.63,1.63]){
      const p=point(u+d,y+.65,v)
      tree(b,p.x,p.y,p.z,4.8+rng(),rng,brick?2.5:4.3)
    }
  }
}

// Wrap the existing south-side pier. Its offset can change with the road grid.
export function seongsuBands(b:Batch,d:number,post:number){
  const p=b.coord(d,post,0),land=vergeLand.get(b.course)
  if(!land?.ground||.934*(p.z-2379)-.357*(p.x-6904)<8)return
  const y=land.ground(p.x,p.z)-p.y+1.39
  b.box('paint',d,post,y,2.36,1.92,1.96,0xedbe3e)
  for(const k of [-1,1])for(const side of [true,false])for(let j=-3;j<=2;j++){
    const stripe=(h:number,top:boolean)=>{
      const r=side?1.18:.98,x=Math.min(r,Math.max(-r,top ? .96+h : h-.96))
      return b.coord(d+(side?k*.993:x),post+(side?x:k*1.193),y+x-h)
    }
    const h=j*.56
    b.quad('paint',stripe(h,false),stripe(h,true),stripe(h+.24,true),stripe(h+.24,false),0x20282c)
  }
}
