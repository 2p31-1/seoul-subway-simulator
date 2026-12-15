import type {Course} from '../course.ts'
import {mix,smoothstep} from '../lines.ts'
import {oksuCut} from './oksu-station.ts'

type XY=[number,number]
// Local metres (east, south). OSM ways 925101288, 630100814,
// 925101292, 925101291, 919400908 and 689266487. Keep the Oksu pier access and
// underpass nodes when simplifying the 3 m asphalt path.
export const oksuCycle:XY[]=[
  [2850,4033],[2881,4005],[2912,3984],[2949,3948],[3004,3881],[3045,3821],[3072,3771],[3115,3676],
  [3134,3643],[3149,3604],[3196,3515],[3215,3476],[3227,3443],[3315,3267],[3387,3130],[3415,3082],
  [3443,3027],[3451,3014],[3472,2989],[3506,2950],[3523,2922],[3542,2902],[3566,2881],[3579,2873],
  [3591,2866],[3618,2853],[3638,2839],[3737,2774],[3869,2676],[4008,2559],[4065,2515],[4102,2469],
  [4144,2416],[4153,2408],[4401,2296],[4420,2290],[4441,2287],[4458,2281],[4562,2225],[4604,2219],
  [4617,2220],[4627,2225],[4641,2216],[4707,2146],[4781,2112],[4834,2066],[4891,2001],
  [4982,1888],[5018,1813],[5044,1770],[5123,1700]
]
// Banks of the Han and Jungnangcheon, OSM 967550720 and 729244032,
// with the two concealed runs beneath Dumo from scripts/seoul/han-water.py.
const bank:XY[]=[
  [2826,4089],[2853,4070],[2867,4050],[2902,4012],[2940,3984],[3003,3927],[3040,3905],[3047,3898],[3053,3891],
  [3078,3851],[3100,3806],[3117,3765],[3119,3750],[3138,3671],[3153,3629],[3217,3503],[3235,3456],[3308,3308],
  [3383,3168],[3404,3138],[3422,3120],[3455,3102],[3476,3062],[3492,3034],
  [3539,2969],[3567,2940],[3784,2764],[3800,2763],[3800,2753],[3887,2689],[4076,2530],[4109,2551],[4134,2540],[4137,2529],
  [4180,2488],[4208,2515],[4214,2479],[4259,2523],[4262,2516],[4330,2453],[4336,2439],
  [4379,2399],[4388,2375],[4419,2349],
  [4444,2334],[4531,2306],[4566,2279],[4599,2274],[4647,2251],[4655,2257],[4704,2223],[4884,2042],[5164,1715]
]

// Cross sections parallel to (1,1) remain ordered through the reverse
// bends at Dumo Bridge. The two axes are shared by the DEM and park mesh.
function section(line:XY[],t:number){
  let i=0,j=line.length-1
  while(j-i>1){
    const k=(i+j)>>1
    if(line[k][0]-line[k][1]<=t)i=k
    else j=k
  }
  const [x,z]=line[i],[u,v]=line[j]
  return Math.SQRT1_2*mix(x+z,u+v,(t-x+z)/(u-v-x+z))
}
// Retain all centreline and shore knots to match the two meshes at tile seams.
export const oksuKnots=[...new Set([...bank,...oksuCycle].map(([x,z])=>x-z))]
  .filter(t=>t>=-1183&&t<=3423).sort((a,b)=>a-b)
export const oksuAxis=(t:number)=>section(oksuCycle,t)
export const oksuWidth=(t:number)=>section(bank,t)-oksuAxis(t)
export const oksuOffset=(x:number,z:number)=>Math.SQRT1_2*(x+z)-oksuAxis(x-z)
const inCourse=(c:Course)=>c.line.code==='Kc'||c.line.code==='K3'

// Carry the two scenery beds over the last terrain triangle before
// Oksu. Keep the exact joint levels used by oksu-station and limit
// the two short approaches to 34.5‰ (0.744 m per unit of x-z).
export function oksuRailLevel(c:Course,x:number,z:number,y:number){
  const t=x-z
  if(c.line.code!=='K3'||x<3190||x>3316||z<3226||z>3490||t< -177||t>85)return y
  const q=oksuOffset(x,z)
  if(q< -31||q> -10)return y
  const approach=q< -20?10.565+(85.7-t)*.0256:9.7845+(86.9-t)*.0256
  return Math.max(y,Math.min(11.16,approach,7.46+.023*(t+177)))
}

// Avoid planting generic trees on the asphalt, paved approaches or
// along the two trails where this scene places its own riparian growth.
export function oksuPath(x:number,z:number){
  if(x>=2308&&x<2765&&z>4070&&z<4444&&(
    approach(x,z,2760,4080,2626,4154)<7||approach(x,z,2626,4154,2591,4182)<7||
    approach(x,z,2591,4182,2521,4248)<7||approach(x,z,2521,4248,2454,4326)<8||
    approach(x,z,2454,4326,2395,4381)<7||approach(x,z,2395,4381,2314,4437)<9
  ))return true
  if(x>=2754&&x<2851&&z>4026&&z<4086&&
     (approach(x,z,2850,4033,2826,4047)<5||approach(x,z,2826,4047,2760,4080)<5))return true
  if(x>=5120&&x<5250&&z>1610&&z<1703&&approach(x,z,5123,1700,5245,1619)<6)return true
  if(x<2840||x>5140||z<1680||z>4050)return false
  if(x>4440&&x<5040&&z>2340&&z<2840&&(
    approach(x,z,4778,2366,4525,2595)<19||
    approach(x,z,4670,2507,4661,2575)<15||
    Math.abs(Math.hypot(x-4562,z-2649)-53)<13||
    approach(x,z,4572,2709,4676,2680)<10||
    approach(x,z,4668,2680,4900,2778)<12||
    approach(x,z,4900,2778,5014,2817)<9||
    approach(x,z,4664,2580,4889,2718)<13
  ))return true
  const t=x-z
  if(t< -1183||t>3423)return false
  const q=oksuOffset(x,z)
  return q>=-5&&q<=oksuWidth(t)+4
}

function approach(x:number,z:number,a:number,b:number,u:number,v:number){
  const dx=u-a,dz=v-b
  const f=Math.min(1,Math.max(0,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz)))
  return Math.hypot(x-a-f*dx,z-b-f*dz)
}

// The local DEM sees the upper carriageway instead of the paths beneath
// it. Keep the existing water mask and railway cut, lowering only the
// flood terrace. The last strip of grass rises into the back slope.
export function oksuGround(c:Course,x:number,z:number,y:number){
  if(!inCourse(c)||x<2740||x>5240||z<1550||z>4170||y<=7.5)return y
  y=oksuCut(c,x,z,y)
  // Both loop ramps pass below the highway at the south end of Yongbi.
  // Remove deck elevation captured in the coarse DEM, leaving the wooded
  // centre of Seoul Forest to the east of the motorway untouched.
  if(x>4420&&x<4990&&z>2330&&z<2840&&y>10.1){
    const d=Math.min(approach(x,z,4780,2375,4530,2594),approach(x,z,4570,2632,4780,2698),
      approach(x,z,4664,2507,4675,2590),approach(x,z,4533,2609,4557,2672))
    const grade=10.1+6.25*smoothstep(4590,4830,x)*smoothstep(2480,2620,z)
    y=Math.min(y,mix(grade,y,smoothstep(54,98,d)))
  }
  // Match line 3's street elevation at the northern station entrance.
  // In the Gyeongui–Jungang scene the DEM includes the elevated station.
  if(c.line.code==='Kc'&&x>3390&&x<3584&&z>2545&&z<2850&&y>13.2){
    const d=Math.min(approach(x,z,3446,2601,3480,2701),approach(x,z,3480,2701,3528,2794))
    y=mix(13.2,y,smoothstep(22,55,d))
  }
  const t=x-z
  if(t< -1260||t>3510)return y
  const q=oksuOffset(x,z)
  // The ridge behind Seobinggo-ro rises 50 m in a single DEM cell.
  // Blend the foothill back to the upper contour, leaving the railway
  // formation and station untouched on both routes.
  if(q< -54&&q> -210&&t> -1070&&t<340){
    const weight=smoothstep(-1070,-710,t)*(1-smoothstep(105,340,t))*
      smoothstep(54,65,-q)*(1-smoothstep(150,210,-q))
    y=mix(y,Math.min(y,15+.43*(-q-54)),weight)
  }
  // A full 32 m grid cell behind the two background tracks prevents
  // the interpolated hillside from crossing their sleeper tops.
  const pad=c.line.code==='K3'?smoothstep(-1160,-910,t)*(1-smoothstep(-120,25,t)):0
  const edge=Math.max(smoothstep(c.line.code==='K3'?29+21*pad:18.5,42+24*pad,-q),smoothstep(0,28,q-oksuWidth(t)),
    smoothstep(1210,1260,-t),smoothstep(3450,3510,t))
  return mix(7.5,y,edge)
}

// Match the profile of Ttukseom-ro on the active and background routes.
export function ttukseomLinkLevel(c:Course,x:number){
  return c.line.code==='K3'?16.8+3.5*smoothstep(3900,4033,x):11.34+.42*smoothstep(3900,4042,x)
}

// On Line 3 the hillside streets were sampled before the background
// railway cut. Keep them near the terrace instead of elevating the
// roads to apartment-roof height. Chain numbers come from seoul-streets.
export function oksuStreetGrade(c:Course,row:number[],x:number,z:number){
  if(c.line.code!=='K3'||x<2700||x>3916||z<2530||z>4100)return
  const chain=row[9]
  if((chain===1250||chain===3779)&&!row[5]||chain===5232||chain===1077){
    const lower=17.95-2.1*smoothstep(2700,2980,x)-2.5*smoothstep(3270,3360,x)-1.12*smoothstep(3400,3480,x)
    if(chain===1250||chain===3779)return lower
    return lower+(1.4+4.65*smoothstep(2905,2992,x))*(1-smoothstep(3369,3480,x))
  }
  if(!row[5]&&(chain===2058||chain===401))return 12.23+4.57*smoothstep(3672,3810,x)
}

// Two one-way viaducts from Hannam to the Jungnangcheon confluence.
// OSM 37395728, 524280031, 1193124016/7, 59059281 and 47072620.
// These local heights are estimates from the train window view, with
// clearance under Dongho Bridge and a smooth rise over the confluence.
export function oksuRoadLevel(c:Course,row:number[],x:number,z:number){
  if(!inCourse(c))return
  // The upper Seobinggo-ro deck (OSM 175357600) overlaps the lower
  // carriageway. Approximate its clearance from the local road profile
  // instead of sampling the steep hillside behind the railway.
  if(c.line.code==='Kc'&&row[9]===5232&&x>=2880&&x<3365&&z>3080&&z<3960){
    return 17.2+3.7*smoothstep(2880,2979,x)+.75*smoothstep(2979,3041,x)
      -3.5*smoothstep(3014,3335,x)-3.25*smoothstep(3288,3351,x)
  }
  if(c.line.code==='Kc'&&row[9]===1077&&x>3340&&x<3450&&z>2900&&z<3110)
    return 14.9+.19*smoothstep(0,75,3100-z)-2.29*smoothstep(0,115,3025-z)
  // Ttukseom-ro splits here. Grade the two carriageways to the same
  // junction, including the narrow OSM 83339292 connecting lane.
  if(x>=3915&&x<=4027&&z>=2420&&z<=2550&&(row[9]===2058||row[9]===3236||row[9]===4876))
    return ttukseomLinkLevel(c,x)
  if(!row[8])return oksuStreetGrade(c,row,x,z)
  if(!row[5]||x<2780||x>4581||z<2400||z>4110)return
  if(x<4104&&(row[4]!==14||Math.abs(oksuOffset(x,z))>65))return
  if(x>=4104&&(z>2585||z<2468))return
  return 16.75+1.55*smoothstep(40,1100,z-x)+2.2*smoothstep(3720,4270,x)
}
