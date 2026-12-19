// 웹 장면 코드는 구간 경계를 넘는 프레임에서 먼 건물, 지형, 선로 칸을 한꺼번에 만든다.
// pace-build.mjs가 그 함수들을 generator로 바꾸고, 여기서 프레임마다 조금씩 진행시킨다.
// 새것이 다 될 때까지 앞의 것을 그대로 보인다. pace.ms가 0이면 웹과 같이 한 번에 끝낸다.
import * as T from 'three'

/** 한 프레임에 쓸 시간(ms). 앱의 화면만 켠다. 비교와 덤프는 0이다. */
export const pace={ms:0}
const clock=()=>globalThis.native?.now?.()??performance.now()
const states=new WeakMap(),active=new Set()
let until=0

/** 장면 갱신을 시작할 때 부른다. */
export const beginFrame=()=>{until=clock()+pace.ms}
/** 아직 만드는 중인 것이 있는지. 마지막 화면을 저장하기 전에 확인한다. */
export const building=()=>active.size>0
/** 앞 장면이 남긴 일을 버린다. */
export const forget=()=>active.clear()
/** owner의 일이 남아 있는지. 앞 일의 결과를 읽는 일은 그동안 기다린다. */
export const busy=owner=>active.has(owner)
export const drain=steps=>{let r;do r=steps.next();while(!r.done);return r.value}

/** owner의 상태를 key로 바꾸는 일을 나눠서 한다. 끝난 프레임에만 참이다.
 * 처음이거나, 마지막으로 바꾼 자리에서 reach(m)보다 멀어졌으면 기다리지 않는다. */
export function paced(owner,key,x,z,reach,start){
  let s=states.get(owner)
  if(!s)states.set(owner,s={key:undefined,job:undefined,x,z})
  if(!s.job){
    if(s.key===key)return false
    s.job={key,x,z,steps:start()};active.add(owner)
  }
  const finish=()=>{Object.assign(s,{key:s.job.key,x:s.job.x,z:s.job.z,job:undefined});active.delete(owner)}
  const away=s.key===undefined?Infinity:Math.hypot(x-s.x,z-s.z)
  if(!pace.ms||away>reach){
    drain(s.job.steps);finish()
    if(s.key!==key){s.job={key,x,z,steps:start()};drain(s.job.steps);finish()}
    return true
  }
  // 빨리 달려 밀리면 시간을 더 준다.
  const end=until+(away>reach*.6?pace.ms*2:0)
  while(clock()<end)if(s.job.steps.next().done){finish();return true}
  return false
}

const deferred=new WeakMap()
/** 묶음 b를 마치기 전에 할 일. 나눠 만들지 않을 때는 바로 한다. */
export function later(b,steps){
  if(!pace.ms)return drain(steps)
  const list=deferred.get(b)
  if(list)list.push(steps);else deferred.set(b,[steps])
}
export function* rest(b){for(const steps of deferred.get(b)??[]){yield;yield* steps}}

const sections=new WeakMap()
/** 선로 칸. 가까운 빈 칸은 바로, 나머지는 앞에서부터 하나씩 만든다. */
export function track(world,make,key,back,front,add){
  let s=sections.get(world)
  if(!s)sections.set(world,s={job:undefined})
  const missing=i=>i>=key-back&&i<=key+front&&!world.track.has(i)
  const done=value=>{const i=s.job.i;s.job=undefined;active.delete(s);if(missing(i))add(i,value);else value.dispose()}
  if(!world.loaded||!pace.ms){
    if(s.job)done(drain(s.job.steps))
    for(let i=key-back;i<=key+front;i++)if(missing(i))add(i,drain(make(i)))
    return
  }
  // 열차가 곧 닿을 곳이 비어 있으면(순간 이동) 기다리지 않는다.
  const near=Math.ceil((world.course.halfTrain+180)/60)
  for(let i=key-Math.min(back,near);i<=key+Math.min(front,near);i++)if(missing(i)){
    if(s.job?.i===i)done(drain(s.job.steps));else add(i,drain(make(i)))
  }
  while(clock()<until){
    if(!s.job){
      let i=key-back
      while(i<=key+front&&!missing(i))i++
      if(i>key+front)return
      s.job={i,steps:make(i)};active.add(s)
    }
    const r=s.job.steps.next()
    if(r.done)done(r.value)
  }
}

// three.js의 다음 함수들은 값마다 객체를 거쳐 느리다. 같은 순서의 같은 계산을 배열에 바로 한다.
const {BufferGeometry,InstancedMesh,Color,ColorManagement,Sphere,Float32BufferAttribute,BufferAttribute}=T
const plain=a=>a&&!a.isInterleavedBufferAttribute&&!a.isGLBufferAttribute&&a.itemSize===3&&a.array instanceof Float32Array&&!a.normalized
const sphereOf=BufferGeometry.prototype.computeBoundingSphere
BufferGeometry.prototype.computeBoundingSphere=function(){
  const p=this.attributes.position
  if(!plain(p)||!p.count||this.morphAttributes.position)return sphereOf.call(this)
  const a=p.array,n=p.count*3
  let x0=Infinity,y0=Infinity,z0=Infinity,x1=-Infinity,y1=-Infinity,z1=-Infinity
  for(let i=0;i<n;i+=3){
    const x=a[i],y=a[i+1],z=a[i+2]
    if(!(x-x===0&&y-y===0&&z-z===0))return sphereOf.call(this)
    if(x<x0)x0=x
    if(x>x1)x1=x
    if(y<y0)y0=y
    if(y>y1)y1=y
    if(z<z0)z0=z
    if(z>z1)z1=z
  }
  const cx=(x0+x1)*.5,cy=(y0+y1)*.5,cz=(z0+z1)*.5
  let most=0
  for(let i=0;i<n;i+=3){
    const x=cx-a[i],y=cy-a[i+1],z=cz-a[i+2],r=x*x+y*y+z*z
    if(r>most)most=r
  }
  this.boundingSphere??=new Sphere()
  this.boundingSphere.center.set(cx,cy,cz)
  this.boundingSphere.radius=Math.sqrt(most)
}
InstancedMesh.prototype.computeBoundingSphere=function(){
  const g=this.geometry
  this.boundingSphere??=new Sphere()
  if(g.boundingSphere===null)g.computeBoundingSphere()
  const {center:{x:px,y:py,z:pz},radius}=g.boundingSphere,m=this.instanceMatrix.array
  let cx=0,cy=0,cz=0,size=-1
  const expand=(x,y,z)=>{
    const a=x-cx,b=y-cy,c=z-cz,q=a*a+b*b+c*c
    if(q>size*size){
      const length=Math.sqrt(q),delta=(length-size)*.5,k=delta/length
      cx+=a*k;cy+=b*k;cz+=c*k;size+=delta
    }
  }
  for(let i=0,o=0;i<this.count;i++,o+=16){
    const e0=m[o],e1=m[o+1],e2=m[o+2],e4=m[o+4],e5=m[o+5],e6=m[o+6],e8=m[o+8],e9=m[o+9],e10=m[o+10]
    const w=1/(m[o+3]*px+m[o+7]*py+m[o+11]*pz+m[o+15])
    const x=(e0*px+e4*py+e8*pz+m[o+12])*w,y=(e1*px+e5*py+e9*pz+m[o+13])*w,z=(e2*px+e6*py+e10*pz+m[o+14])*w
    const r=radius*Math.sqrt(Math.max(e0*e0+e1*e1+e2*e2,e4*e4+e5*e5+e6*e6,e8*e8+e9*e9+e10*e10))
    if(r<0)continue
    if(size<0){cx=x;cy=y;cz=z;size=r;continue}
    if(cx===x&&cy===y&&cz===z){size=Math.max(size,r);continue}
    let a=x-cx,b=y-cy,c=z-cz
    const k=1/(Math.sqrt(a*a+b*b+c*c)||1)
    a=a*k*r;b=b*k*r;c=c*k*r
    expand(x+a,y+b,z+c);expand(x-a,y-b,z-c)
  }
  this.boundingSphere.center.set(cx,cy,cz)
  this.boundingSphere.radius=size
}
const normalsOf=BufferGeometry.prototype.computeVertexNormals
BufferGeometry.prototype.computeVertexNormals=function(){drain(normals(this))}
/** computeVertexNormals를 나눠서 한다. */
export function* normals(g){
  const position=g.attributes.position,old=g.attributes.normal
  if(!g.index||!plain(position)||old&&(!plain(old)||old.count!==position.count))return normalsOf.call(g)
  if(!old)g.setAttribute('normal',new BufferAttribute(new Float32Array(position.count*3),3))
  else old.array.fill(0)
  const normal=g.attributes.normal,p=position.array,n=normal.array,index=g.index.array,count=g.index.count,part=60000
  for(let from=0;from<count;from+=part){add(p,n,index,from,Math.min(count,from+part));yield}
  for(let from=0;from<n.length;from+=part){unit(n,from,Math.min(n.length,from+part));yield}
  normal.needsUpdate=true
}
function add(p,n,index,from,to){
  for(let i=from;i<to;i+=3){
    const a=index[i]*3,b=index[i+1]*3,c=index[i+2]*3
    const bx=p[b],by=p[b+1],bz=p[b+2]
    const cx=p[c]-bx,cy=p[c+1]-by,cz=p[c+2]-bz,ax=p[a]-bx,ay=p[a+1]-by,az=p[a+2]-bz
    const x=cy*az-cz*ay,y=cz*ax-cx*az,z=cx*ay-cy*ax
    n[a]+=x;n[a+1]+=y;n[a+2]+=z
    n[b]+=x;n[b+1]+=y;n[b+2]+=z
    n[c]+=x;n[c+1]+=y;n[c+2]+=z
  }
}
function unit(n,from,to){
  for(let i=from;i<to;i+=3){
    const x=n[i],y=n[i+1],z=n[i+2],k=1/(Math.sqrt(x*x+y*y+z*z)||1)
    n[i]=x*k;n[i+1]=y*k;n[i+2]=z*k
  }
}
const hexOf=Color.prototype.setHex,channel=new Float64Array(256)
let known=false
Color.prototype.setHex=function(hex,space=T.SRGBColorSpace){
  if(space!==T.SRGBColorSpace||!ColorManagement.enabled||ColorManagement.workingColorSpace!==T.LinearSRGBColorSpace)return hexOf.call(this,hex,space)
  if(!known){
    for(let i=0;i<256;i++)channel[i]=hexOf.call(this,i<<16).r
    known=true
  }
  hex=Math.floor(hex)
  this.r=channel[hex>>16&255];this.g=channel[hex>>8&255];this.b=channel[hex&255]
  return this
}
