import {CatmullRomCurve3,Vector3} from 'three'

type Point=[number,number]
type Pier={
  name:string;latin:string;x:number;z:number;angle:number
  width:number;depth:number;levels:number;lands:[number,number,number][]
}

// Centre and along-shore bearing in the Seoul metre grid. Local +Z faces
// the channel. Projected OSM outlines cross-checked with operator maps.
// The final shore ramp height is estimated from the rendered terrain.
export const piers:Pier[]=[
  {name:'마곡',latin:'MAGOK',x:-11850,z:-1002,angle:-2.52,width:45,depth:20,levels:1,lands:[[-11884,7.2,-975],[-11869,7.2,-964]]},
  {name:'망원',latin:'MANGWON',x:-7366,z:1268,angle:.806,width:45,depth:22,levels:3,lands:[[-7336,7.15,1241],[-7349,7.15,1231]]},
  {name:'여의도',latin:'YEOUIDO',x:-3846,z:4116,angle:-2.37,width:64,depth:24,levels:3,lands:[[-3886,7.15,4140],[-3872,7.15,4155]]},
  {name:'압구정',latin:'APGUJEONG',x:3400,z:4364,angle:2.317,width:42,depth:22,levels:3,lands:[[3428,8,4405],[3440,8,4393]]},
  {name:'옥수',latin:'OKSU',x:3533,z:3019,angle:-.978,width:40,depth:10,levels:1,lands:[[3485.4,8.06,2997.8]]},
  {name:'서울숲',latin:'SEOUL FOREST',x:5576,z:3144,angle:.47,width:37,depth:13,levels:1,lands:[[5577,7.25,3099]]},
  {name:'뚝섬',latin:'TTUKSEOM',x:7821,z:4126,angle:.35,width:47,depth:14,levels:3,lands:[[7827,7.4,4093],[7843,7.4,4099]]},
  {name:'잠실',latin:'JAMSIL',x:9439,z:5242,angle:3.011,width:41,depth:15,levels:3,lands:[[9438,8.4,5291],[9455,8.4,5288]]}
]

// Two lateral pairs and intermediate yellow buoys on Jamsil's approach.
// Estimated from Seoul photographs, aligned to the rendered bend.
// https://mediahub.seoul.go.kr/archives/2018112
export const jamsilBuoys=[
  [9234,5086,0xd6241b],[9259,5019,0x009755],
  [9294,5119,0xffb310],[9337,5065,0xffb310],
  [9330,5155,0xffb310],[9387,5116,0xffb310],
  [9359,5198,0xd6241b],[9420,5164,0x009755]
]

// Seoul winter timetable, 2026-12-01 to 2027-02-28. Each direction has
// eight hourly departures. Segment times exclude the five-minute dwell.
// https://scpm.seoul.go.kr/seoul-policy/evt0324
export const riverLines=[
  {first:11*60+22,from:0,to:2}, {first:13*60,from:2,to:0},
  {first:12*60+22,from:2,to:7}, {first:11*60,from:7,to:2}
]
const minutes=[19,18,29,10,14,15,14]

// OSM ways 1490035963, 1441742054, 1527717246, 1527378115, 1527378114
// and 1443233864 at Jamsu. Waypoints approximate the route for scenery.
// Passage through the islands and between piers follows the rendered
// bridges. The approach to each landing is parallel to the pontoon.
const via:Point[][]=[
  [[-11706,-1062],[-11502,-970],[-9667,342],[-9103,698],[-8190,1114],[-7770,1232],[-7568,1327],[-7490,1346]],
  [[-7284,1579],[-6322,2543],[-6113,2672],[-5847,2818],[-4779,3238],[-4243,3502],[-4009,3661],[-3809,3868],[-3784,3948]],
  [[-3714,4065],[-3609,4094],[-2657,5067],[-2410,5280],[-2162,5469],[-2053,5537],[-1343,5854],[-806,5985],[366,6025],[552,5980],[1175,5853],[1608,5644],[1782,5520],[2701,4736],[3190,4445]],
  [[3261,4174],[3228,3967],[3274,3864],[3500,3480],[3560,3310],[3580,3140]],
  [[3610,3067],[3647,3098],[3693,3091],[3780,3044],[4065,3093],[4730,3328],[5020,3389],[5120,3369],[5380,3210]],
  [[5667,3347],[5763,3434],[6406,3875],[7095,4266],[7220,4285],[7566,4160],[7720,4171]],
  [[7880,4622],[7970,4744],[8094,4820],[8668,5012],[9252,5057],[9352,5136]]
]
export const hullLength=35,beam=9.5
function alongside(p:Pier,s:number,extra=0){
  const off=p.depth*.5+beam*.5+1.9+extra
  return new Vector3(p.x+s*Math.cos(p.angle)-off*Math.sin(p.angle),0,
    p.z+s*Math.sin(p.angle)+off*Math.cos(p.angle))
}
const paths=new Map<number,CatmullRomCurve3>()
function path(i:number){
  let curve=paths.get(i)
  if(curve)return curve
  const a=piers[i],b=piers[i+1]
  const points=via[i].map(([x,z])=>new Vector3(x,0,z))
  const ahead=(p:Pier)=>Math.sign(Math.cos(p.angle))
  curve=new CatmullRomCurve3([alongside(a,0),alongside(a,ahead(a)*12,2.5),i===4?alongside(a,16,42):i===6?alongside(a,24,58):alongside(a,ahead(a)*36,17),
    ...points,i===0?alongside(b,-16,50):alongside(b,-ahead(b)*36,17),alongside(b,-ahead(b)*12,2.5),alongside(b,0)])
  // Align length samples to the spline knots. Mixing a long reach and
  // a short berth approach in one sample otherwise jolts the hull.
  curve.arcLengthDivisions=(curve.points.length-1)*128
  paths.set(i,curve)
  return curve
}

export type Sailing={line:number;trip:number;section:number;x:number;z:number;heading:number;speed:number;boarding:number;at?:number}
function ease(t:number){return t*t*(3-2*t)}
// Ten per cent of a run at each end is spent accelerating / braking.
// Scale both phases so that each arrival still hits the published minute.
function position(line:number,trip:number,i:number,t:number,reverse:boolean,at?:number):Sailing{
  const curve=path(i)
  const ramp=.1
  const s=t<ramp?t*t/(2*ramp):t>1-ramp?1-ramp-(1-t)**2/(2*ramp):t-ramp*.5
  const u=s/(1-ramp),dir=reverse?-1:1
  const len=curve.getLength()
  const p=curve.getPointAt(u)
  const v=curve.getPointAt(Math.min(1,u+22/len)).sub(curve.getPointAt(Math.max(0,u-22/len))).normalize()
  // Approach the common span at Dangsan and Hannam. Opposing trips
  // meet away from these two crossings on the published timetable.
  const gap=i===1?Math.abs(p.x+6150):i===2?Math.abs(p.x-3190):Infinity
  const lane=dir*(3+5*ease(Math.min(1,gap/135)))*ease(Math.min(1,Math.max(0,Math.min(u,1-u)*len-65)/130))
  const speed=len*Math.min(1,t/ramp,(1-t)/ramp)/((1-ramp)*minutes[i]*60)
  // The catamaran crabs sideways on the last boat length instead of
  // pivoting its bow or stern into the floating pontoon.
  const distance=Math.min(u,1-u)*len
  const dock=piers[u<.5?i:i+1].angle
  const forward=dock+(Math.cos(dock)<0?Math.PI:0)
  const target=Math.atan2(v.z,v.x)
  const turn=Math.atan2(Math.sin(target-forward),Math.cos(target-forward))
  const heading=forward+turn*ease(Math.min(1,distance/62))+(reverse?Math.PI:0)
  return {line,trip,section:i,x:p.x-lane*v.z,z:p.z+lane*v.x,heading,speed,at,boarding:0}
}

// KST seconds on the same service clock as the metro. The predeparture
// and end-of-trip berth windows are illustrative, not fleet assignments.
export function riverSailings(clock:number){
  const now=((clock%86400)+86400)%86400
  const out:Sailing[]=[]
  if(now<10*3600||now>22*3600)return out
  for(const [line,{first,from,to}] of riverLines.entries()){
    const reverse=to<from,dir=reverse?-1:1
    for(let trip=0;trip<8;trip++){
      let elapsed=now-(first+trip*60)*60
      if(elapsed< -105)break
      for(let start=from;start!==to;start+=dir){
        const end=start+dir,section=Math.min(start,end)
        const run=minutes[section]*60
        const depart=run+(end===to?105:300)
        if(elapsed<=depart){
          const t=Math.max(0,Math.min(1,elapsed/run))
          const ship=position(line,trip,section,reverse?1-t:t,reverse,t===0?start:t===1?end:undefined)
          if(ship.at!==undefined){
            const left=t===0?-elapsed:Math.min(elapsed-run,depart-elapsed)
            ship.boarding=ease(Math.min(1,left/3))
          }
          out.push(ship)
          break
        }
        elapsed-=run+300
      }
    }
  }
  return out
}
