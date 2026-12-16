import type {Batch} from './geometry.ts'

// The five open 8F pitches and two on 10F follow the aerial footprint.
// HDC Living Park opening notice 262 and PLAB Football stadium 27.
// The mesh spacing, roof services and the smaller Kc footprint are estimates.
export function yongsanRoof(b:Batch,d:number,center:number,end:number){
  const dir=b.course.dir,at=(t:number)=>d+dir*t,x=(q:number)=>center+dir*q
  const rim=0xb7b7ae,frame=0x87918e,line=0xe1e6dc
  const scale=(end-80)/97.8
  const south=(t:number)=>80+(t-80)*scale
  const part=(t:number,q:number,y:number,w:number,h:number,l:number,color:number)=>
    b.box('base',at(t),x(q),y,w,h,l,color)

  function pitch(t:number,u:number,floor:number,w:number,l:number){
    const turf=floor+.14,top=turf+5.4
    part(t,u,floor+.06,w,.16,l,0x407758)
    const mark=(q:number,v:number,a:number,z:number)=>part(t+v,u+q,turf+.018,a,.036,z,line)
    for(const s of [-1,1]){
      mark(0,s*(l/2-.8),w-1.5,.12)
      mark(s*(w/2-.8),0,.12,l-1.5)
      // Low kickboards, upright net supports and overhead tension cables.
      const side=u+s*w/2,back=t+s*l/2
      part(t,side,turf+.38,.14,.76,l,0x345347)
      part(back,u,turf+.38,w,.76,.14,0x345347)
      for(const y of [turf+2.6,top]){
        part(t,side,y,.1,.1,l,frame)
        part(back,u,y,w,.1,.1,frame)
      }
    }
    for(let i=0,n=Math.ceil(w/5);i<=n;i++){
      const q=u+(i/n-.5)*w
      for(const s of [-1,1])part(t+s*l/2,q,top-2.7,.13,5.4,.13,frame)
      part(t,q,top,.07,.07,l,rim)
    }
    for(let i=0,n=Math.ceil(l/5);i<=n;i++){
      const v=t+(i/n-.5)*l
      if(i&&i<n)for(const s of [-1,1])part(v,u+s*w/2,top-2.7,.13,5.4,.13,frame)
      part(v,u,top,w,.07,.07,rim)
    }
    if(w>l)mark(0,0,.12,l-1.5)
    else mark(0,0,w-1.5,.12)
    for(const s of [-1,1]){
      const goal=s*(Math.max(w,l)/2-.8)
      for(const k of [-1,1]){
        const post=k*1.5
        part(t+(w>l?post:goal),u+(w>l?goal:post),turf+1,.12,2,.12,line)
      }
      part(t+(w>l?0:goal),u+(w>l?goal:0),turf+2,w>l?.12:3.12,.12,w>l?3.12:.12,line)
      if(w>l)mark(goal-s*4,0,.12,8)
      else mark(0,goal-s*4,8,.12)
      for(const k of [-1,1]){
        if(w>l)mark(goal-s*2,k*4,4,.12)
        else mark(k*4,goal-s*2,.12,4)
      }
    }
    const ring=(a:number)=>b.coord(at(t+2.57*Math.sin(a)),x(u+2.57*Math.cos(a)),turf+.02)
    for(let j=0;j<12;j++)b.rod('base',ring(j*Math.PI/6),ring((j+1)*Math.PI/6),.105,line,.055)
  }

  part(south(129),0,32.5,119,.08,97*scale,0xaaa49a)
  for(const s of [-1,1]){
    part(south(129),s*59.6,33.08,.4,1.18,97*scale,rim)
    part(south(129+s*48),0,33.08,119.4,1.18,.4,rim)
    pitch(65,23*s,42.57,40,19)
  }
  for(const [t,q,w,l] of [[164,31,40,20],[164,-26,40,20],[132,43,20,36],[120,10,36,20],[133,-39,20,36]]){
    pitch(south(t),q,32.54,w,l*scale)
  }
  // Lift housings, paired service ducts and raised ventilation banks.
  for(const q of [-33,36]){
    part(south(95),q,33.64,20,2.2,19*scale,0x8e9293)
    for(let i=-2;i<=2;i++){
      part(south(95),q+3.5*i,34.91,2.6,.37,15*scale,0x686e6d)
      for(let j=-3;j<=3;j++)part(south(95+j*2),q+3.5*i,35.15,2.5,.14,.35,rim)
    }
  }
  for(const q of [1,22]){
    part(south(144),q,34.54,10,4,7*scale,0xcac7bd)
    part(south(144),q,36.62,10.6,.22,7.5*scale,0x727a7a)
  }
  for(const q of [-22,-20])part(south(120),q,33.21,1.1,1.45,51*scale,frame)

  // Central gridded skylight and rows of rooftop plant on the main block.
  part(-20,-3,43.12,29,1.11,42,0x455b65)
  for(let i=-5;i<=5;i++)part(-20,-3+i*2.83,43.8,.22,.35,42,rim)
  for(let i=-7;i<=7;i++)part(-20+i*2.95,-3,43.8,29,.35,.22,rim)
  // Raised ridge and triangular steel trusses over alternate glazing bars.
  part(-20,-3,46.2,.42,.42,42,frame)
  for(let i=-7;i<=7;i+=2){
    const t=-20+i*2.95,ridge=b.coord(at(t),x(-3),46.2)
    part(t,-3,45,.26,2.4,.26,frame)
    for(const s of [-1,1]){
      const foot=b.coord(at(t),x(-3+s*14.15),43.8)
      b.rod('base',foot,ridge,.16,frame,.32)
    }
  }
  for(const s of [-1,1]){
    for(const off of [54,68])part(0,off*s,43.1,1.1,1.05,138,frame)
    for(let i=-4;i<=4;i++){
      const q=s*61,t=i*15.4
      part(t,q,43.79,9,2.44,11.1,0xb4b6b2)
      for(const k of [-1,1])b.pole('base',at(t+k*2.52),x(q),45.18,2.08,.39,0x454a48)
    }
  }
}
