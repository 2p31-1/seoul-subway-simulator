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

// The two-metre grid is already continuous. Look for a turn concentrated
// in just a few map vertices, not an ordinary circular arc. The second
// difference on a short chord estimates the local curvature vector. The
// wider chord estimates the sustained turn through the same point.
export function smoothRailCurves(x:Float64Array,z:Float64Array,tunnels:Uint8Array,line:Line,track:Track,
  halfPlatform:(s:TrackStop)=>number,step:number,margin:number){
  const n=x.length,short=6/step,long=42/step
  const blend=new Float32Array(n)
  const sharp=1/225,contrast=1/750
  let detected=false
  for(let i=long;i<n-long;i++){
    const dx=(x[i-short]+x[i+short]-2*x[i])/36
    const dz=(z[i-short]+z[i+short]-2*z[i])/36
    if(dx*dx+dz*dz<sharp*sharp)continue
    const ex=dx-(x[i-long]+x[i+long]-2*x[i])/1764
    const ez=dz-(z[i-long]+z[i+long]-2*z[i])/1764
    if(ex*ex+ez*ez<contrast*contrast)continue
    detected=true
    blend.fill(1,i-18,i+19)
  }
  if(!detected)return

  // Leave the full vehicle sweep, station limits, switches, water spans
  // and individually surveyed structures untouched. Reserve the support
  // of the blend kernel as well, so its tails cannot enter an anchor.
  const taper=11
  const protect=(a:number,b:number)=>{
    const extra=3*taper*step
    blend.fill(0,Math.max(0,Math.floor((a+margin-extra)/step)),Math.max(0,Math.ceil((b+margin+extra)/step)+1))
  }
  for(const s of track.stops){
    const half=halfPlatform(s)+(s.siding?170:24)
    protect(s.d-half,s.d+half)
    const station=line.stops[s.i]
    if(station.name==='용산')protect(s.d-2000,s.d+2000)
    if(line.code.startsWith('K1')&&station.name==='구로')protect(s.d-3300,s.d+3300)
    if(station.code==='K119')protect(s.d-700,s.d+700)
  }
  if(track.han){
    const {yongsan,noryangjin}=track.han
    protect(Math.min(yongsan,noryangjin)-700,Math.max(yongsan,noryangjin)+700)
  }
  for(const [a,b] of track.water??[])protect(a-70,b+70)
  for(const section of track.sections??[])if(section.single){
    for(const d of section.single)protect(d-100,d+100)
  }

  // A gentler correction on the surface keeps fixed overhead structures
  // and nearby buildings in place. Blend through the portals too.
  for(let i=0;i<n;i++)if(!tunnels[i])blend[i]*=.45

  // Three symmetric box filters give a quadratic spline ramp at each
  // edge. No discontinuous switch between the fitted and untouched road.
  const work=new Float32Array(n)
  for(let pass=0;pass<3;pass++){
    let sum=0
    for(let i=0;i<n;i++){
      sum+=(blend[i+taper]??0)-(blend[i-taper-1]??0)
      work[i]=sum/(2*taper+1)
    }
    blend.set(work)
  }

  // Two cubic B-spline knot averages on the control polygon (1:4:1).
  // Keep the original chainage and elevation for every sample.
  const h=14/step
  for(const axis of [x,z]){
    const original=axis.slice()
    for(let i=h*2;i<n-h*2;i++){
      const weight=blend[i]
      if(weight<=0)continue
      const offset=original[i-h*2]+original[i+h*2]+8*(original[i-h]+original[i+h])-18*original[i]
      axis[i]+=weight*offset/36
    }
  }
}
