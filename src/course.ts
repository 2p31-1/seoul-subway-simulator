import {clamp, mix, segment, smoothstep, type Dir, type Line, type Point, type Stop} from './lines.ts'
import {easeRailCurves} from './seoul/rail-curves.ts'

export interface TrackStop {
  d:number;i:number;side:Dir;src:number;span?:number;platformLength?:number;width?:number;level?:string
  layout?:'side'|'island'|'stacked'|'twin';platform?:string
  siding?:'outer'|'inner'|'through'|'bypass'|'flank'|'middle'|'beside'|'behind';parallel?:boolean
  /** Length of the platform north and south of the stop, where the train does
   * not stop at its middle. */
  reach?:[north:number,south:number]
  // The road passes this station without a platform of its own.
  absent?:boolean
  ground?:number;railZ?:number;platformDepth?:number;elevationSource?:'toei'|'shared'|'published'|'model'
}
export type Platform = TrackStop & {stop:Stop; index:number; half:number; outside:boolean; edge:number}
export type HanCrossing = {north:number;south:number;yongsan:number;noryangjin:number;road:'main'|'local'|'express'}
export type Track = {sections?:import('./seoul/track-spacing.ts').RunningSection[];han?:HanCrossing;service?:import('./seoul/service.ts').Service;opposite?:Dir;changeAt?:number;path:Point[];stops:TrackStop[];zones:[distance:number,tunnel:0|1,kmh:number][];profile:[d:number,altitude:number,half:number][];water?:[number,number][];
  /** Ground along the track, where stations alone do not describe it. */
  ground?:[d:number,altitude:number][];
  /** Points of the ground between two stations that leave the straight line. */
  field?:[d:number,altitude:number][];
  /** The land beside open cuts, distance and level, one list for each leg. */
  surface?:[d:number,level:number][][];
  /** The part that runs over roads of the map (seoul/rail-map.ts), with their
   * rail levels. Its plan needs no fairing. */
  rails?:{from:number,to:number,level:[d:number,y:number][]}}
export type Tracks = Record<string,[Track,Track]>
export type Frame = {x:number;y:number;z:number;dx:number;dz:number;yaw:number;pitch:number;roll:number}
export type Profile = {tunnel:boolean;limit:number;curve:number;grade:number}
const STEP=2
const margin=500

let promise:Promise<Tracks>|null=null
export function loadTracks(){
  if(!promise) promise=fetch('./data/courses.json').then(r=>r.json()).catch(e=>{promise=null;throw e})
  return promise!
}
const range=(arr:{d:number}[],d:number)=>segment(arr,d,s=>s.d)
function mixAngle(a:number,b:number,t:number){return a+Math.atan2(Math.sin(b-a),Math.cos(b-a))*t}

// The same constraint must apply from either end of an S-bend. Pin a
// zero between opposite signs before clipping, so a high value on one
// side cannot force the wrong rail up on the other side.
function limitCant(rise:Float32Array){
  const rate=.00125*STEP
  for(let i=1;i<rise.length;i++){
    if(rise[i]*rise[i-1]<0){
      rise[i-1]=Math.sign(rise[i-1])*Math.min(Math.abs(rise[i-1]),rate/2)
      rise[i]=Math.sign(rise[i])*Math.min(Math.abs(rise[i]),rate/2)
    }
  }
  for(let i=1;i<rise.length;i++)rise[i]=clamp(rise[i],Math.min(0,rise[i-1])-rate,Math.max(0,rise[i-1])+rate)
  for(let i=rise.length-2;i>=0;i--)rise[i]=clamp(rise[i],Math.min(0,rise[i+1])-rate,Math.max(0,rise[i+1])+rate)
}

/** Smooth the changes of grade into the level stretches in stations.
 * Heights are based on the GSI surface, public depths and estimates.
 * They are not as-built rail survey elevations. */
export function elevation(profile:Track['profile'],d:number){
  const i=segment(profile,d,p=>p[0])
  const [a,y,r]=profile[i],[b,z,s]=profile[i+1]
  const length=b-a-s-r, ease=Math.min(70,length*.145)
  const x=clamp(d-a-r,0,length)
  const run=x<ease?x*x/(2*ease):x>length-ease?length-ease-(length-x)**2/(2*ease):x-ease/2
  return mix(y,z,run/(length-ease))
}
function loopPath(path:Point[],lap:number){
  const [x,z]=path[0],[a,b]=path.at(-2)!,[u,v]=path[1]
  // The cut inside an existing chord is not an extra survey vertex.
  const split=Math.abs((x-a)*(v-z)-(z-b)*(u-x))<1e-7
  const before=path.findIndex(p=>p[2]>=lap-margin)
  const after=path.findIndex(p=>p[2]>=margin)
  return [
    ...path.slice(Math.max(0,before-2),-1).map<Point>(([x,z,d])=>[x,z,d-lap]),
    ...path.slice(split?1:0,split?-1:undefined),
    ...path.slice(1,after+2).map<Point>(([x,z,d])=>[x,z,d+lap])
  ]
}
/** Physical metres along the chosen directional track. East +X, north -Z. */
export class Course {
  line:Line
  dir:Dir
  stations:Platform[]
  track:Track
  length:number
  halfTrain:number
  lengthOfCar:number
  private x:Float64Array
  private z:Float64Array
  private y:Float32Array
  private heading:Float64Array
  private bank:Float32Array
  private curves:Float32Array
  private speed:Float32Array
  private advisory:Float32Array
  private tunnels:Uint8Array
  constructor(line:Line,dir:Dir,tracks:Tracks,{smoothCurves=true}={}) {
    this.line=line;this.dir=dir
    const data=this.track=tracks[line.code][dir>0?0:1]
    this.length=data.stops.at(-1)!.d
    this.halfTrain=line.train.count*line.train.length/2
    this.lengthOfCar=line.train.length
    // Surveyed station structures can extend beyond a six-car formation.
    // span is an inferred length, so retain its tighter clamp elsewhere.
    const halfPlatform=(s:TrackStop)=>s.platformLength!==undefined?s.platformLength*.5:
      clamp((s.span||0)/2,this.halfTrain+5,this.halfTrain+16)
    const n=Math.ceil((this.length+2*margin)/STEP)+1
    const X=this.x=new Float64Array(n),Z=this.z=new Float64Array(n)
    const H=this.heading=new Float64Array(n),Y=this.y=new Float32Array(n)
    const C=this.curves=new Float32Array(n),V=this.speed=new Float32Array(n)
    const T=this.tunnels=new Uint8Array(n)
    const signs=this.advisory=new Float32Array(n)
    const raw=new Float64Array(n)
    // Sample the real approach on both sides of the loop seam. Include
    // adjacent vertices so the curve fit sees the same bend at both ends.
    const path=this.closedCircuit&&this.length>2*margin?loopPath(data.path,this.length):data.path
    let j=0,q=0
    for(let i=0;i<n;i++){
      const d=i*STEP-margin
      while(j+2<path.length && path[j+1][2]<d)j++
      while(q+1<data.zones.length && data.zones[q+1][0]<=d)q++
      const a=path[j],b=path[j+1],f=(d-a[2])/(b[2]-a[2])
      X[i]=mix(a[0],b[0],f); Z[i]=mix(a[1],b[1],f)
      V[i]=Math.min(line.max,data.zones[q][2]||line.max)
      T[i]=data.zones[q][1]
      Y[i]=elevation(data.profile,d)
    }
    if(data.rails){
      const {from,to,level}=data.rails
      for(let i=Math.ceil((from+margin)/STEP),k=1;i*STEP-margin<=to;i++){
        const d=i*STEP-margin
        while(k<level.length-1&&level[k][0]<d)k++
        const [a,y]=level[k-1],[b,z]=level[k]
        Y[i]=mix(y,z,(d-a)/(b-a))
      }
    }
    if(smoothCurves&&line.code.startsWith('K'))easeRailCurves(X,Z,T,line,path===data.path?data:{...data,path},halfPlatform,STEP,margin)
    else{
      const xs=X.slice(),zs=Z.slice()
      // Flatten cartographic vertices into a continuous tangent.
      for(let i=0;i<n;i++){
        let x=0,z=0,w=0
        for(let h=-17;h<=17;h++){
          const p=clamp(i+h,0,n-1),a=Math.exp(-h*h/61)
          x+=xs[p]*a;z+=zs[p]*a;w+=a
        }
        X[i]=x/w; Z[i]=z/w
      }
    }
    for(let i=0;i<n;i++){
      const a=Math.max(i-3,0),b=Math.min(n-1,i+3)
      raw[i]=Math.atan2(X[a]-X[b],Z[a]-Z[b])
      H[i]=i>0?mixAngle(H[i-1],raw[i],1):raw[i]
    }
    this.bank=new Float32Array(n)
    let guide=line.max
    for(let i=n-1;i>=0;i--){
      const a=Math.max(0,i-7),b=Math.min(n-1,i+7)
      C[i]=(H[b]-H[a])/((b-a)*STEP)
      const curveV=Math.max(28,Math.sqrt(1.02/Math.max(.0001,Math.abs(C[i])))*3.6)
      const upper=Math.min(V[i]-.8,curveV)
      guide=Math.min(Math.sqrt((guide/3.6)**2+1.18*STEP)*3.6,upper)
      signs[i]=guide
    }
    // Seoul reports R140 at Gwanghwamun (https://news.seoul.go.kr/citybuild/archives/200564).
    // The short chord picks up individual map vertices there. Use a longer
    // heading baseline within the sustained arc, keeping local tangents at
    // the reverse curves and the original conservative driving advisory.
    if(line.code.startsWith('K1')){
      const j=data.stops.findIndex(s=>line.stops[s.i].name===(dir===1?'종각':'시청'))
      const end=data.stops[j+1]
      if(j>=0&&end&&line.stops[end.i].name===(dir===1?'시청':'종각')){
        const half=60/STEP,last=this.ix(end.d)
        for(let i=this.ix(data.stops[j].d);i<last;i++){
          const arc=(H[i+half]-H[i-half])/120
          if(C[i]*arc>0)C[i]=mix(C[i],arc,smoothstep(1/250,1/180,Math.abs(arc)))
        }
      }
    }
    // Estimate equilibrium cant from signed curvature, then smooth over a
    // bogie transition. These are design assumptions, not survey data.
    if(line.code.startsWith('K')&&line.train.gauge>0&&line.code!=='Kp'){
      const gauge=line.train.gauge+.067
      const rise=new Float32Array(n)
      for(let i=0;i<n;i++){
        const a=Math.max(0,i-16),b=Math.min(n-1,i+16)
        const curvature=(H[b]-H[a])/((b-a)*STEP)
        rise[i]=clamp(gauge*curvature*(V[i]*.78/3.6)**2/9.81,-.13,.13)
      }
      // Positive yaw turns left in this frame, raising the right rail.
      // The long averaging window can straddle a reversal. Stop the
      // transition at the local inflection, regardless of running side.
      const filtered=this.bank
      for(let i=0,sum=0;i<n;i++){
        if(!i)for(let j=0;j<=10;j++)sum+=rise[j]
        else sum+=(rise[i+10]??0)-(rise[i-11]??0)
        // Straight tangents can carry roundoff of either sign after yaw unwrap.
        if(Math.abs(C[i])<1e-10||sum*C[i]>=0)filtered[i]=sum/21
      }
      // Keep the platform and the whole boarding envelope level. Limit
      // change of rail height to 1.25 mm per metre in both directions.
      for(const s of data.stops){
        const half=halfPlatform(s)+35
        filtered.fill(0,this.ix(s.d-half),this.ix(s.d+half)+1)
        // All four Seongsu roads leave one level slab. Only branch stop
        // nodes are at the leading cab.
        if((line.code==='K2'||line.code==='K2S')&&line.stops[s.i].code==='211'){
          const centre=s.d-(line.code==='K2S'?99:0)
          filtered.fill(0,this.ix(centre-155),this.ix(centre+155)+1)
        }
      }
      limitCant(filtered)
      for(let i=0;i<n;i++)this.bank[i]=Math.asin(filtered[i]/gauge)
    }
    this.stations=data.stops.map((s,index)=>{
      const half=halfPlatform(s)
      return {...s,stop:line.stops[s.i],half,index,outside:!this.tunnel(s.d),edge:this.platformEdge(s,half)}
    })
  }
  // The Seoul circle is rotated to the chosen departure station.
  // Only a complete circuit shares track on either side of distance zero.
  get closedCircuit(){
    return this.line.code==='K2'&&this.line.stops[0].code===this.line.stops.at(-1)!.code
  }
  /** Local layout coordinates put the opposite line at positive x.
   * Keep signs readable when placing this layout on right-running tracks. */
  layoutSign(d:number):Dir{
    const {opposite=1,changeAt}=this.track
    return changeAt!==undefined&&d>=changeAt?(opposite===1?-1:1):opposite
  }
  doorSide(s:TrackStop):Dir{return (s.side*this.layoutSign(s.d)) as Dir}
  /** The wheelsets follow the track. A long rigid coach joins the two
   * bogie pivots on a chord and overhangs the outside of bends at each end. */
  coach(d:number):Frame{
    const span=this.lengthOfCar*.348
    const a=this.frame(d-span),b=this.frame(d+span)
    const dx=b.x-a.x,dz=b.z-a.z,n=Math.hypot(dx,dz)||1
    return {x:(a.x+b.x)/2,y:(a.y+b.y)/2,z:(a.z+b.z)/2,
      dx:dx/n,dz:dz/n,yaw:Math.atan2(-dx,-dz),pitch:Math.atan2(b.y-a.y,n),roll:(a.roll+b.roll)/2}
  }
  /** Lateral extent of the coach at the longitudinal coordinate z in that
   * coach's local frame. Used for clearance and retractable boarding plates. */
  bodyEdge(centre:number,z:number,side:Dir,body=this.coach(centre)){
    side=(side*this.layoutSign(centre)) as Dir
    const p=this.frame(centre-z)
    const x=body.x-body.dx*z-body.dz*side*this.line.train.width*.5
    const y=body.z-body.dz*z+body.dx*side*this.line.train.width*.5
    return side*((x-p.x)*(-p.dz)+(y-p.z)*p.dx)
  }
  private platformEdge(st:TrackStop,half:number){
    const car=this.line.train,extent=car.length*.5
    let swept=car.width*.5+.028
    // Sample moving and stopped cars. Use a small additional allowance for
    // suspension movement, track tessellation and the curved screen-door sill.
    for(let centre=st.d-half-extent;centre<=st.d+half+extent;centre+=1){
      const p=this.coach(centre)
      for(let z=-extent;z<=extent+.01;z+=1){
        if(Math.abs(centre-z-st.d)>half+.5)continue
        swept=Math.max(swept,this.bodyEdge(centre,z,st.side,p))
      }
    }
    return swept+.06
  }
  travelIndex(i:number){return this.dir===1?i:this.stations.length-1-i}
  before(d:number){return this.stations[range(this.stations,d)]}
  nearest(d:number){const first=this.before(d),second=this.stations[first.index+1]; return d-first.d<second.d-d?first:second}
  surfaceLevel(d:number){
    // The land beside a cut is known in more detail than the ground of its leg.
    for(const leg of this.track.surface??[])if(d>=leg[0][0]&&d<=leg.at(-1)![0]){
      const i=Math.max(1,leg.findIndex(p=>p[0]>=d)),p=leg[i-1],q=leg[i]
      return mix(p[1],q[1],(d-p[0])/(q[0]-p[0]))
    }
    const land=this.track.ground
    if(land){
      let i=1
      while(i<land.length-1&&land[i][0]<d)i++
      const [a,b]=[land[i-1],land[i]]
      return mix(a[1],b[1],clamp((d-a[0])/(b[0]-a[0]),0,1))
    }
    const a=this.before(d),b=this.stations[a.index+1]
    // The ground between two stations is a straight line unless the leg
    // has points of its own.
    let from=a.d,to=b.d,low=a.ground??0,high=b.ground??0
    for(const [at,y] of this.track.field??[]){
      if(at>from&&at<=d){from=at;low=y}
      else if(at>d&&at<to){to=at;high=y}
    }
    return mix(low,high,clamp((d-from)/(to-from),0,1))
  }
  /** Route distance for the generalised map. */
  chainage(d:number){
    const a=this.before(d),b=this.stations[a.index+1]
    return mix(a.stop.d,b.stop.d,clamp((d-a.d)/(b.d-a.d),0,1))
  }
  private ix(d:number){return clamp(Math.round((d+margin)/STEP),1,this.x.length-2)}
  limit(d:number){return this.speed[this.ix(d)]}
  tunnel(d:number){return !!this.tunnels[this.ix(d)]}
  suggested(d:number){return this.advisory[this.ix(d)]}
  curvature(d:number){return this.curves[this.ix(d)]}
  grade(d:number){const i=this.ix(d);return (this.y[i+1]-this.y[i-1])/(2*STEP)}
  frame(d:number):Frame{
    const t=clamp((d+margin)/STEP,1,this.x.length-2), i=t|0, f=t-i
    const yaw=mix(this.heading[i],this.heading[i+1],f)
    return {x:mix(this.x[i],this.x[i+1],f),y:mix(this.y[i],this.y[i+1],f),z:mix(this.z[i],this.z[i+1],f),
      dx:-Math.sin(yaw),dz:-Math.cos(yaw),yaw,pitch:Math.atan(this.grade(d)),roll:mix(this.bank[i],this.bank[i+1],f)}
  }
  place(d:number,lateral:number,height=0){
    const p=this.frame(d)
    p.x-=p.dz*lateral;p.z+=p.dx*lateral;p.y+=height
    return p
  }
}
