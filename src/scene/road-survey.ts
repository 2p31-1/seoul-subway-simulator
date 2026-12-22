/**
 * Local checks against MOLIT's 2026-12-01 MOCT_LINK (EPSG:5186, LANES is
 * directional) https://its.go.kr/nodelink/nodelinkRef, release DF_223.
 * OSM has separate one-way carriageways here, often with no lane count.
 * The old extractor assigned the full road width to EACH carriageway.
 *
 * Retain the OSM bends and crossings. The table gives approximate lateral
 * corrections (metres south, by x) to undo the excessive median separation
 * from roads.py divide(). Interpolating the same shared nodes avoids cracks
 * at tile boundaries. Width uses the simulator's 3.25 m pitch, not a
 * surveyed curb width. Chain salts are local selectors, not OSM way IDs.
 */
import {ringLanes,ringRoad} from './teal-overpass.ts'

interface Check {
  road:string
  z:[number,number]
  lanes:number
  original:number
  east:boolean
  offsets:[number,number][]
  median?:boolean
  /** A north-south road: z is then the x range, east means south, and
   *  offsets are metres east by z. */
  meridian?:boolean
}
const checks:Record<number,Check>={
  // Achasan-ro, Ttukseom to Seongsu: links 10300091xx/92xx,
  // 10300075xx/76xx and 10300067xx/68xx. Stop before the Konkuk flare.
  6461:{road:'아차산로',z:[1970,2660],lanes:3,original:4,east:true,
    offsets:[[5870.5,0],[5990,-2],[6200,-1.7],[6420,0],[6790,-.7],[7150,-1.5],[7450,-1.2],[7606,0]]},
  4552:{road:'아차산로',z:[1970,2660],lanes:3,original:4,east:false,
    offsets:[[5870.4,0],[6200,.5],[6420,2.1],[6790,1.6],[7150,.8],[7450,1.1],[7598,0]]},
  // Noryangjin-ro, links 11900057xx–60xx, 63xx/64xx, 51xx/52xx.
  // Seoul's central bus corridor: https://mediahub.seoul.go.kr/archives/162243
  2220:{road:'노량진로',z:[5780,5940],lanes:3,original:5,east:true,median:true,
    offsets:[[-4607.8,-1.3],[-4200,-1.8],[-3800,-2.1],[-3410,-3.1],[-2750,-2.9],[-2310,-2],[-2158,0]]},
  8025:{road:'노량진로',z:[5780,5940],lanes:3,original:5,east:false,median:true,
    offsets:[[-4076.9,1.9],[-3820,2.5],[-3410,1.5],[-2750,1.6],[-2310,2.6],[-2161,0]]},
  6303:{road:'노량진로',z:[5780,5940],lanes:3,original:3,east:false,median:true,
    offsets:[[-4643,0],[-4077,0]]},
  2613:{road:'노량진로',z:[5780,5940],lanes:3,original:3,east:true,median:true,
    offsets:[[-4644,0],[-4608,0]]},
  // Nodeul-ro past the fish market. Use the main links 11900067xx/68xx
  // and 11900073xx/74xx, not the ramps to the market and the riverbank.
  2207:{road:'노들로',z:[5440,5730],lanes:2,original:5,east:true,
    offsets:[[-4275.5,-4.1],[-4110,-2.5],[-3820,-.8],[-3250,-.5],[-2730,-1],[-2199.9,0]]},
  3585:{road:'노들로',z:[5440,5730],lanes:2,original:5,east:false,
    offsets:[[-4276.4,4.1],[-4110,3.5],[-3820,5.7],[-3250,6],[-2730,4.5],[-2166.1,0]]},
  // Dongil-ro, Suraksan to Nowon. Both one-way halves carry the lane count
  // of the whole road. The same road is mapped as 4+4 just north of here.
  1292:{road:'동일로',z:[6850,7300],lanes:4,original:8,east:true,meridian:true,
    offsets:[[-11825.4,3.9],[-11770,6.7],[-10000,6.7],[-9944.3,3]]},
  7264:{road:'동일로',z:[6850,7300],lanes:4,original:8,east:false,meridian:true,
    offsets:[[-11831.3,-3],[-11770,-6.7],[-10000,-6.7],[-9951.3,-3]]}
}
function shift(check:Check,x:number){
  const points=check.offsets
  for(let i=1;i<points.length;i++){
    const [a,start]=points[i-1],[b,end]=points[i]
    if(x<=b)return start+(end-start)*Math.max(0,(x-a)/(b-a))
  }
  return points[points.length-1][1]
}
function survey(row:number[]){
  const [x,z,u,v,,bridge,forward,back,freeway,salt]=row
  // Manyang-ro 14ga-gil merges obliquely into Manyang-ro. Project the
  // outer sidewalk corner too (7 m carriageway + 1.64 m paving, 10 cm lip).
  // Both incoming ways share one crossing node. Give the zebra to the
  // through road alone. Slide its intermediate point south on the straight
  // by 2 m so the signal (2.54 m beyond the zebra) also clears the branch.
  const local=row[4]===7&&!bridge&&!freeway&&forward===1&&back===1
  if(local&&salt===3826&&x===-2983&&u===x&&z===5852&&v===5831){
    const out=row.slice()
    out[3]+=2
    return out
  }
  if(local&&u===-2983&&v===5820&&
     (salt===2315&&x===-2971&&z===5827||salt===3826&&x===-2983&&z===5831)){
    const setback=Math.ceil(10*(3.5*Math.hypot(12,7)+5.24*7)/12)
    const centre=salt===2315?0:29
    if(row[17]>=setback&&row[18]===centre)return row
    const out=row.slice()
    if(centre){
      out[1]+=2
      out[10]-=20
    }
    out[17]=Math.max(row[17]??0,setback)
    out[11]=centre?2:0
    out[18]=centre
    return out
  }
  if(row[4]===7&&forward===2&&!back&&ringRoad(row)){
    const out=row.slice()
    out[4]=ringLanes.width
    out[6]=ringLanes.lanes
    return out
  }
  // Dongho-ro beside Oksu station (Line 3). The map gives this way five lanes,
  // but keeps its line 11–13 m from the middle of the tracks, as on the bridge
  // with two. Five lanes would run across the platform, which ends at 7.7 m.
  if(salt===1884&&forward===5&&row[4]===17&&z>2580&&v>2580){
    const out=row.slice()
    out[4]=7;out[6]=2
    return out
  }
  const check=checks[salt]
  if(!check||bridge||back||freeway||row[21]===2||forward!==check.original||
     (row[22]&&String(row[22])!==check.road))return row
  const [from,to,side,far]=check.meridian?[z,v,x,u]:[x,u,z,v]
  if((to>from)!==check.east||
     Math.min(from,to)<check.offsets[0][0]||Math.max(from,to)>check.offsets[check.offsets.length-1][0]||
     Math.min(side,far)<check.z[0]||Math.max(side,far)>check.z[1])return row
  const out=row.slice(),axis=check.meridian?0:1
  out[axis]=side+shift(check,from)
  out[axis+2]=far+shift(check,to)
  out[4]=check.lanes*3.25+.62
  out[6]=check.lanes
  if(out[18]){
    const delta=Math.hypot(out[2]-out[0],out[3]-out[1])-Math.hypot(u-x,v-z)
    out[18]=Math.max(0,out[18]+Math.round(delta*10))
  }
  if(check.median)out[21]=2
  return out
}
export function surveyRoads(rows:number[][]):number[][]{
  let updated:number[][]|undefined
  rows.forEach((row,i)=>{
    const fixed=survey(row)
    if(fixed===row)return
    updated??=rows.slice()
    updated[i]=fixed
  })
  return updated??rows
}
