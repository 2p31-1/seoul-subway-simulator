import type {Track,TrackStop} from '../course.ts'
import type {Line} from '../lines.ts'

type XY=[number,number]

// scripts/seoul/metro.py projects stations onto the express path, then
// replaces its first point with a local stop marker. At Dongducheon,
// Kwangwoon Univ., Yongsan, Dongincheon and Gosaek this short link doubles
// back or jumps across the yard. Use the preceding and following bearings
// as cubic Hermite tangents. Preserve the stop marker and rejoin the mapped
// express rail before the next station. This lead is an approximation.
export function joinExpressLeg(legs:XY[][],first:number){
  if(!first||legs[first].length<4)return legs
  const [a,b,c]=legs[first],previous=legs[first-1].at(-2)
  if(!previous)return legs
  const vx=a[0]-previous[0],vz=a[1]-previous[1],entry=Math.hypot(vx,vz)
  const bx=b[0]-a[0],bz=b[1]-a[1],jump=Math.hypot(bx,bz)
  const cx=c[0]-b[0],cz=c[1]-b[1],after=Math.hypot(cx,cz)
  // A short connector turns over 35 degrees, while the tracks to either
  // side continue within ten degrees of the same direction.
  if(!entry||!after||jump>35||bx*vx+bz*vz>=jump*entry*Math.cos(35*Math.PI/180)||
    vx*cx+vz*cz<entry*after*Math.cos(Math.PI/18))return legs
  const link=legs[first]
  const i=link.findIndex(p=>Math.hypot(p[0]-a[0],p[1]-a[1])>=200)
  if(i<2||i+1>=link.length)return legs
  const [x,z]=link[i],dx=link[i+1][0]-x,dz=link[i+1][1]-z,exit=Math.hypot(dx,dz)
  if(!exit)return legs
  const length=Math.hypot(x-a[0],z-a[1])
  const lead:XY[]=[a]
  for(let j=1;j<24;j++){
    const t=j/24,f=t*t*(3-2*t),u=t*(1-t)**2*length/entry,v=t*t*(1-t)*length/exit
    lead.push([a[0]+f*(x-a[0])+u*vx-v*dx,a[1]+f*(z-a[1])+u*vz-v*dz])
  }
  const result=legs.slice()
  result[first]=[...lead,...link.slice(i)]
  return result
}

// OSM vertices sit on the rail, but the straight chords between them make
// every bend a polygon. Bend a stiff rail through the vertices instead:
// among all roads within a tolerance of the map, take the one whose
// curvature changes least along its length. A bend becomes one arc whose
// curvature rises and falls gradually at either end like a transition curve,
// and digitising noise of the same size cannot make an S-bend.
//
// Each axis minimises sum(w*(p-q)^2)+sum(third difference^2). The weight is
// stationary at w=stiffness*(error/tolerance)^4/tolerance^2, a sixth-power
// well that leaves small errors free and stops short of twice the tolerance.
// The normal equations are banded and are factored as LDL' once per pass.
const stiffness=1e-7,passes=10
export function fairRails(x:Float64Array,z:Float64Array,tolerance:Float64Array,tightest?:Float64Array){
  const n=x.length,w=new Float64Array(n).fill(stiffness)
  if(n<8)return
  const u=new Float64Array(n),v=new Float64Array(n),pivot=new Float64Array(n)
  // Solve for the shift p-q rather than p. With weights this small, the
  // rounding of coordinates tens of kilometres from the origin shows.
  const right=(q:Float64Array)=>{
    const t=new Float64Array(n)
    for(let i=0;i+3<n;i++){
      const k=3*(q[i+1]-q[i+2])+(q[i+3]-q[i])
      t[i]+=k;t[i+1]-=3*k;t[i+2]+=3*k;t[i+3]-=k
    }
    return t
  }
  const rx=right(x),rz=right(z)
  const la=new Float64Array(n),lb=new Float64Array(n),lc=new Float64Array(n)
  const last=tightest?passes+8:passes
  for(let pass=0;pass<last;pass++){
    for(let i=0;i<n;i++){
      // Rows of D'D for the third difference, short at either end.
      const e=Math.min(i,n-1-i),f=Math.min(i-1,n-1-i),g=Math.min(i-2,n-1-i)
      let d=(e===0?1:e===1?10:e===2?19:20)+w[i],p=rx[i],q=rz[i]
      let a=0,b=0,c=0
      if(i>2){
        c=-1/pivot[i-3]
        d-=c*c*pivot[i-3];p-=c*u[i-3];q-=c*v[i-3]
      }
      if(i>1){
        b=((g===0?3:6)-(i>2?c*pivot[i-3]*la[i-2]:0))/pivot[i-2]
        d-=b*b*pivot[i-2];p-=b*u[i-2];q-=b*v[i-2]
      }
      if(i>0){
        a=((f===0?-3:f===1?-12:-15)-(i>1?b*pivot[i-2]*la[i-1]:0)-(i>2?c*pivot[i-3]*lb[i-1]:0))/pivot[i-1]
        d-=a*a*pivot[i-1];p-=a*u[i-1];q-=a*v[i-1]
      }
      pivot[i]=d;la[i]=a;lb[i]=b;lc[i]=c;u[i]=p;v[i]=q
    }
    for(let i=n-1;i>=0;i--){
      let p=u[i]/pivot[i],q=v[i]/pivot[i]
      if(i+1<n){p-=la[i+1]*u[i+1];q-=la[i+1]*v[i+1]}
      if(i+2<n){p-=lb[i+2]*u[i+2];q-=lb[i+2]*v[i+2]}
      if(i+3<n){p-=lc[i+3]*u[i+3];q-=lc[i+3]*v[i+3]}
      u[i]=p;v[i]=q
    }
    if(pass===last-1)break
    if(tightest)relax(x,z,u,v,tolerance,tightest)
    for(let i=0;i<n;i++){
      const t=tolerance[i]*tolerance[i],r=(u[i]*u[i]+v[i]*v[i])/t
      w[i]=Math.max(1e-12,Math.min(1,Math.cbrt(w[i]*w[i]*stiffness*r*r/t)))
    }
  }
  for(let i=0;i<n;i++){x[i]+=u[i];z[i]+=v[i]}
}

// Plans of a bored tunnel can cut a corner into a few short chords. Where
// the fitted bend is tighter than trains of this line can take, let the rail
// leave the map further on both sides, up to eight metres. Zero in tightest
// keeps the tolerance as it is.
function relax(x:Float64Array,z:Float64Array,u:Float64Array,v:Float64Array,tolerance:Float64Array,tightest:Float64Array){
  const n=x.length,reach=40
  let done=0
  for(let i=7;i+7<n;i++){
    const limit=tightest[i]
    if(!limit)continue
    const dx=x[i-7]+u[i-7]+x[i+7]+u[i+7]-2*(x[i]+u[i])
    const dz=z[i-7]+v[i-7]+z[i+7]+v[i+7]-2*(z[i]+v[i])
    // Second difference over 14 m, on the two-metre grid.
    if((dx*dx+dz*dz)*limit*limit<=196*196)continue
    const end=Math.min(n-1,i+reach)
    for(let j=Math.max(done,i-reach);j<=end;j++)if(tightest[j])tolerance[j]=Math.min(8,tolerance[j]*1.3)
    done=end+1
  }
}

// How far the fitted rail may leave the map, in metres. Aerial photographs
// place an open track within about half a metre, while an underground
// alignment is drawn from plans. Surveyed yards carry structures at fixed
// coordinates, so stay close to the mapped rail there.
export const yardTolerance=.2
export function easeRailCurves(x:Float64Array,z:Float64Array,tunnels:Uint8Array,line:Line,track:Track,
  halfPlatform:(s:TrackStop)=>number,step:number,margin:number){
  const n=x.length,path=track.path,tolerance=new Float64Array(n)
  const slack=new Float64Array(n),dx=new Float64Array(n),dz=new Float64Array(n)
  // Curvature of the circle through each vertex and its neighbours.
  const bends=path.map(([a,b],i)=>{
    if(!i||i===path.length-1)return 0
    const [u,v,s]=path[i-1],[p,q,e]=path[i+1]
    const dx=a-u,dz=b-v,ex=p-a,ez=q-b
    return 2*Math.atan2(dx*ez-dz*ex,dx*ex+dz*ez)/(e-s)
  })
  for(let i=0,j=0;i<n;i++){
    const d=i*step-margin
    while(j+2<path.length&&path[j+1][2]<d)j++
    const [a,b,s]=path[j],[u,v,e]=path[j+1],length=e-s,f=(d-s)/length
    tolerance[i]=tunnels[i]?2:.45
    if(f<=0||f>=1)continue
    // Put the chord of a steady bend back on its arc. Where only one end
    // turns, the map cannot tell a straight from a bend: allow for both.
    // Bends are drawn with closer points, so a long chord is a straight.
    const p=bends[j],q=bends[j+1],rise=f*(1-f)*Math.min(length*length,150**4/(length*length))/2
    const steady=p*q>0?Math.sign(p)*Math.min(1.5,rise*Math.min(Math.abs(p),Math.abs(q))):0
    dx[i]=steady*(v-b)/length;dz[i]=-steady*(u-a)/length
    slack[i]=Math.min(1,rise*Math.max(Math.abs(p),Math.abs(q))-Math.abs(steady))
  }
  const hold=(a:number,b:number,limit:number,exact=false)=>{
    const last=Math.min(n-1,Math.ceil((b+margin)/step))
    for(let i=Math.max(0,Math.floor((a+margin)/step));i<=last;i++){
      tolerance[i]=Math.min(tolerance[i],limit)
      if(exact)slack[i]=dx[i]=dz[i]=0
    }
  }
  for(const s of track.stops){
    const half=halfPlatform(s)+24,station=line.stops[s.i]
    hold(s.d-half,s.d+half,1)
    // Rails shared with the model of a yard or of another service.
    if(line.code.startsWith('K1')&&station.name==='구로')hold(s.d-1500,s.d+1500,yardTolerance)
    if(line.code==='K1'&&station.name==='구일')hold(s.d-500,s.d+500,yardTolerance,true)
    // The rebuilt terminal at Incheon stands on straight parallel tracks.
    if(line.code==='K1'&&station.code==='161')hold(s.d-half-120,s.d+half+120,.01,true)
    if(station.code==='K119')hold(s.d-700,s.d+700,yardTolerance,true)
  }
  const [from,to]=['효창공원앞','용산'].map(name=>track.stops.find(s=>line.stops[s.i].name===name))
  if(from&&to)hold(Math.min(from.d,to.d),Math.max(from.d,to.d),yardTolerance,true)
  if(track.han){
    const {yongsan,noryangjin}=track.han
    hold(Math.min(yongsan,noryangjin)-700,Math.max(yongsan,noryangjin)+700,yardTolerance)
    // North of Yongsan the scenery has its own copy of both Line 1 tracks.
    const north=yongsan+Math.sign(yongsan-noryangjin)*1500
    hold(Math.min(yongsan,north),Math.max(yongsan,north),yardTolerance,true)
  }
  // The crossover beyond Gaebong (guroAlignment). Four fixed roads are drawn
  // relative to this diagonal, so it keeps its length.
  const diagonal=path.find(([x])=>x===-11377.2||x===-11374.7)
  if(line.code==='K1'&&diagonal)hold(diagonal[2]-90,diagonal[2]+90,.05,true)
  // Roads of the map are smooth already.
  if(track.rails)hold(track.rails.from,track.rails.to,.01,true)
  const slope=.01*step
  for(let i=1;i<n;i++)tolerance[i]=Math.min(tolerance[i],tolerance[i-1]+slope)
  for(let i=n-2;i>=0;i--)tolerance[i]=Math.min(tolerance[i],tolerance[i+1]+slope)
  for(let i=0;i<n;i++){tolerance[i]+=slack[i];x[i]+=dx[i];z[i]+=dz[i]}
  // Assumed design minima: the oldest downtown bends, later metros, light rail.
  const radius=/^K[12]/.test(line.code)?140:/^K[bjklmnp]/.test(line.code)?60:180
  const tightest=new Float64Array(n)
  for(let i=0;i<n;i++)if(tunnels[i])tightest[i]=radius
  for(const s of track.stops){
    const half=halfPlatform(s)
    tightest.fill(0,Math.max(0,Math.floor((s.d-half+margin)/step)),Math.ceil((s.d+half+margin)/step)+1)
  }
  fairRails(x,z,tolerance,tightest)
}
