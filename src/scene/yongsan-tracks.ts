import {elevation,type Course,type Frame,type Track} from '../course.ts'
import {clamp,mix,segment} from '../lines.ts'
import {fairRails,yardTolerance} from '../seoul/rail-curves.ts'
import {alignRamp,hyochangHeight,yongsanCrest,yongsanHeight} from '../seoul/yongsan-profile.ts'

export type YongsanPoint=Frame&{s:number}
export type YongsanTrack={
  start:number,end:number,bridgeStart:number,bridgeEnd:number,
  points:YongsanPoint[],point:(s:number)=>YongsanPoint
}

// Chainage increases towards Yongsan, independently of the camera direction.
// The plan coordinates are in the same local grid as scripts/seoul/extract.py.
// Rail levels are estimates. Match the playable station flats and vertical
// curves exactly, including the separate arrival and departure chainages.
type Profile=Track['profile']
const ground=(n:number):Profile=>[[n,24.5,109],[0,22.5,109]]
const commuter=(h:number):Profile=>[[h,hyochangHeight,89],[-yongsanCrest,yongsanHeight,0],[0,22.5,89]]
const connector:Profile=[[-3000,20,100],[-1420,24.5,109],[-yongsanCrest,yongsanHeight,0],[0,22.5,89]]

function alignment(origin:number,coords:[number,number][],profile:Profile,start:number,end:number,
  bridgeStart:number,bridgeEnd:number,tolerance=yardTolerance):YongsanTrack{
  let s=origin
  const path=coords.map(([x,z],i)=>{
    if(i)s+=Math.hypot(x-coords[i-1][0],z-coords[i-1][1])
    const point:[number,number]=[x,z]
    alignRamp(point)
    return {s,x:point[0],z:point[1]}
  })
  // Fit the rail on Course's two-metre grid with the tolerance it keeps in
  // this yard. The two connector roads part at a switch, so keep them closer
  // to the map. Extend the end tangents so the approach has no flat spots.
  const n=Math.ceil((end+82-start)/2),x=new Float64Array(n),z=new Float64Array(n)
  for(let i=0;i<n;i++){
    const d=start-40+2*i,j=segment(path,d,p=>p.s),a=path[j],b=path[j+1],f=(d-a.s)/(b.s-a.s)
    x[i]=mix(a.x,b.x,f);z[i]=mix(a.z,b.z,f)
  }
  fairRails(x,z,new Float64Array(n).fill(tolerance))
  const smoothed=Array.from(x.subarray(17,n-17),(x,i)=>({x,z:z[i+17]}))
  const points:YongsanPoint[]=[]
  for(let i=3;i<smoothed.length-3;i++){
    const a=smoothed[i-3],b=smoothed[i+3],d=start+2*(i-3)
    const len=Math.hypot(b.x-a.x,b.z-a.z),dx=(b.x-a.x)/len,dz=(b.z-a.z)/len
    points.push({...smoothed[i],s:d,y:elevation(profile,d),dx,dz,yaw:Math.atan2(-dx,-dz),
      pitch:Math.atan((elevation(profile,d+2)-elevation(profile,d-2))/4),roll:0})
  }
  const point=(s:number):YongsanPoint=>{
    s=clamp(s,start,end)
    const i=Math.min(points.length-2,Math.floor((s-start)/2))
    const a=points[i],b=points[i+1],f=(s-a.s)/(b.s-a.s)
    const dx=mix(a.dx,b.dx,f),dz=mix(a.dz,b.dz,f)
    return {s,x:mix(a.x,b.x,f),y:mix(a.y,b.y,f),z:mix(a.z,b.z,f),dx,dz,
      yaw:Math.atan2(-dx,-dz),pitch:mix(a.pitch,b.pitch,f),roll:0}
  }
  if(points.at(-1)!.s>end)points[points.length-1]=point(end)
  return {start,end,bridgeStart,bridgeEnd,points,point}
}

function build(){
  // OSM 308993311/307, the pair from Hyochang Park. Start at the tunnel mouth.
  const down=alignment(-1052.184,[
    [-961,3203.3],[-937.4,3227.4],[-933.1,3232.5],[-852.5,3342.3],[-824.2,3388.5],
    [-810.4,3412],[-804.5,3422.9],[-795.9,3440.5],[-786.8,3462.6],[-782.7,3477.7],
    [-778.2,3493.7],[-774.9,3510.5],[-772.5,3528.1],[-771.1,3546.2],[-770.2,3567.1],
    [-771.5,3593.4],[-775.2,3618.8],[-775.9,3621.9],[-782.3,3648.7],[-787.5,3667.3],
    [-791.4,3679.2],[-798,3695.7],[-810.5,3718.6],[-828.8,3746.3],[-845.2,3768.4],
    [-861.3,3785.8],[-873.3,3797.6],[-889.9,3812.2],[-901.1,3822.1],[-915.7,3835],
    [-942,3861.7],[-952.8,3874.1],[-1019.8,3935.3],[-1157.6,4059.2]
  ],commuter(-1493.145),-1008,-140,-738.26,-517.47)
  const up=alignment(-1087.626,[
    [-998.5,3181.3],[-963.1,3208.7],[-939.3,3236.2],[-856.4,3344.6],[-823,3395.1],
    [-813.1,3413.5],[-808,3423.9],[-799.2,3441.9],[-790.9,3464.3],[-786.6,3477.8],
    [-782.2,3494.5],[-779,3510.2],[-777.1,3523.2],[-774.7,3546.6],[-774,3567.9],
    [-776.3,3594.4],[-778.4,3613.9],[-779.5,3621.2],[-786.2,3650],[-795.5,3678],
    [-807.1,3705],[-817.4,3723],[-840.4,3755.7],[-868,3785.8],[-943.3,3855.1],
    [-948.4,3859.1],[-982.3,3889.7],[-991.6,3898.5],[-1024.5,3929.7],[-1028.3,3933.3],
    [-1286,4165.7]
  ],commuter(-1483.491),-1008,-140,-733.08,-514.98)
  // OSM 308993740/317153983, Line 1 below the crossing.
  const oneDown=alignment(-1544.262,[
    [-585.9,2702.8],[-582.7,2933.6],[-583.7,2997.8],[-585.1,3032.3],[-588.1,3081.9],
    [-591.6,3127.7],[-595.4,3171.6],[-598.7,3209.6],[-602.5,3253],[-607.4,3293.9],
    [-613.7,3339.2],[-619.7,3376.6],[-624.9,3401],[-633.3,3430.1],[-640.9,3454.7],
    [-651.8,3480.2],[-668.2,3513],[-685.1,3542],[-698.7,3563.2],[-715,3585.2],
    [-733.8,3607.7],[-751,3626.4],[-813.3,3690.4],[-829.4,3705.6],[-889.6,3766.5],
    [-946.6,3818.8],[-1002.2,3870.1],[-1032.6,3897.6],[-1039.2,3903.6],[-1044,3907.9],
    [-1295,4136.5]
  ],ground(-1422.62),-1450,-140,-1450,-140)
  const oneUp=alignment(-1527.513,[
    [-596.2,2715.4],[-595.2,2831.6],[-594.6,2940.6],[-593.8,3014.6],[-594.9,3071],
    [-597.6,3128.2],[-602.5,3206.3],[-607.2,3254.1],[-612.1,3298.5],[-616.7,3330.8],
    [-623,3369.9],[-630.3,3403.5],[-643.4,3446.6],[-657,3479.4],[-675.5,3516.6],
    [-694.9,3549.1],[-710.7,3572.1],[-738.2,3605.5],[-755.1,3623.9],[-825.9,3696.4],
    [-854.2,3725.1],[-873.1,3744.2],[-888.8,3760.1],[-931.3,3798.2],[-947.1,3813.7],
    [-993.4,3855.3],[-1003.3,3864.1],[-1046.3,3902.2],[-1056.9,3911.7],[-1309.7,4144.8]
  ],ground(-1418.36),-1450,-140,-1450,-140)
  // OSM relation 12239797. The single Gyeongbu III approach splits at
  // (-698.7,3447). Keep the parallel shunting road separate over Line 1.
  const ktx=alignment(-1929.949,[
    [-614.1,2309.6],[-613.3,2345.5],[-613.1,2511.4],[-613.5,2676.7],[-613.3,2708.3],
    [-613,2797],[-612,2966.6],[-612.2,3064.8],[-617.9,3136.2],[-620.6,3171.1],
    [-626,3224.3],[-629.9,3272.8],[-632.8,3286.5],[-636,3304.6],[-638.8,3320],
    [-647.1,3341.8],[-653.2,3361.9],[-660.9,3377.7],[-667.8,3392.7],[-675.1,3406.3],
    [-698.7,3447],[-721.1,3487.6],[-739.7,3526.7],[-744.5,3537.9],[-747.7,3548.3],
    [-749.5,3554.6],[-753.2,3567.2],[-756,3578.8],[-766.6,3638.8],[-769,3655.2],
    [-775.4,3679.3],[-779,3691.2],[-784.4,3704.3],[-790.4,3717],[-797.5,3728.1],
    [-807,3740],[-819.6,3759.7],[-828.6,3768.4],[-838,3780.4],[-846.9,3787.4],
    [-853.8,3794.2],[-862.6,3802],[-882.9,3818],[-909.6,3836.7],[-942,3861.7],
    [-958.1,3874.2],[-963.6,3879.3],[-965.4,3881],[-992.7,3906.6],[-1022.9,3932.5],
    [-1029.2,3937.7]
  ],connector,-1890,-245,-664.3,-555.18,.05)
  const spur=alignment(-777.035,[
    [-698.7,3447],[-719.2,3479.6],[-728.8,3496.9],[-737.6,3514.8],[-746.9,3537],
    [-753.4,3554.2],[-756.4,3563.5],[-761.2,3584.2],[-765.3,3609.7],[-774.3,3659.3],
    [-779.8,3677.9],[-785.1,3691.7],[-790.4,3704.3],[-797.4,3718.6],[-802.6,3726.6],
    [-817.7,3748.1],[-838.7,3770.1],[-857.2,3788.1],[-901.1,3822.1]
  ],connector,-777.03,-337.75,-656.34,-549.08,.05)
  return {ktx,spur,down,up,oneDown,oneUp}
}

let tracks:ReturnType<typeof build>|undefined
type Junction=ReturnType<typeof build>&{yongsan:number,from:number,to:number}
const cache=new WeakMap<Course,Junction|null>()
export function yongsanTracks(c:Course):Junction|undefined{
  const previous=cache.get(c)
  if(previous!==undefined)return previous??undefined
  const code=c.line.code
  const st=(code==='Kc'||c.track.han)&&c.stations.find(s=>s.stop.name==='용산')
  if(!st){cache.set(c,null);return}
  const yongsan=st.d,a=yongsan-c.dir*(code==='Kc'?1300:2300),b=yongsan+c.dir*400
  tracks??=build()
  const junction={...tracks,yongsan,from:Math.min(a,b),to:Math.max(a,b)}
  cache.set(c,junction)
  return junction
}

export function yongsanTrainPath(c:Course){
  const hub=yongsanTracks(c)
  if(!hub)return
  const {ktx,yongsan,from,to}=hub
  return {...ktx,yongsan,from,to}
}
