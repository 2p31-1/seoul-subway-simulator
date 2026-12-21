import {random,tint,type Batch,type ProfilePoint,type Shade} from './geometry.ts'
import type {Course} from '../course.ts'
import {bankFoot} from './rail-ground.ts'

// Bearings and legs are from Munsan towards Seoul. Fractions are estimates
// along each leg; the two directions have independently traced centre lines.
type Interval=[from:number,to:number,side:-1|0|1,kind:'yard'|'cut'|'field']
const margins:Record<string,Interval[]>={
  // OSM 410724968, Munsan depot. The opposite side looks over paddy
  // fields (16 m land cover). K5031 window view 0XOtOw_jRxs 45–205 s.
  '문산 파주':[[.04,.49,1,'yard'],[.18,.68,-1,'field'],[.69,.93,1,'field']],
  // Wollong sidings and container stacks: OSM 1158397337, K5031 380 s.
  '파주 월롱':[[.1,.72,1,'field'],[.76,.95,1,'yard'],[.59,.94,-1,'field']],
  '금촌 금릉':[[.5,.92,1,'field']],
  '금릉 운정':[[.15,.85,1,'field']],
  // KORAIL Rtw5IQgPVdw 210–270 s: a deep, two-sided cutting.
  '풍산 백마':[[.035,.79,0,'cut']],
  '백마 곡산':[[.08,.83,-1,'field']],
  '곡산 대곡':[[.09,.4,-1,'field'],[.72,.95,1,'yard']],
  '대곡 능곡':[[.15,.96,1,'yard']],
  // Goyang depot and the Susaek fan: OSM 375641588, 985768713,
  // 985768712, 985768711 and 1068779325. Tracks come from seoul-yards.
  '능곡 행신':[[.06,.95,1,'yard']],
  '행신 강매':[[0,1,1,'yard']],
  '강매 한국항공대':[[0,.41,1,'yard']],
  '한국항공대 수색':[[.54,.97,1,'yard'],[.66,.96,-1,'yard']]
}

// The Seoul and Jungang services use different pairs through the yard.
// Project the outermost centreline on each service normal. Values sampled
// from seoul.json at the given percentages, rounded to metres. The first
// and third columns of offsets are towards Seoul, the others to Munsan.
type Section=[percent:number,kc:number,kcBack:number,kcs:number,kcsBack:number]
const corridors:Record<string,Section[]>={
  '대곡 능곡':[[0,0,28,0,28],[11.4,0,28,0,28],[12.6,0,26,0,26],[16.8,0,17,0,17],
    [20,0,15,0,15],[59.2,0,16,0,16],[72,0,15,0,15],[76.6,0,18,0,18],
    [81.4,0,32,0,32],[83.8,0,35,0,35],[100,0,36,0,36]],
  '능곡 행신':[[0,0,36,0,36],[8.8,0,36,0,36],[10,0,34,1,34],[15.4,1,22,1,22],
    [20,1,19,1,19],[26.8,0,20,1,20],[32.8,0,28,5,24],[34.6,0,29,5,24],
    [42.2,0,28,5,23],[54.4,0,30,5,23],[64.2,0,33,7,24],[68.8,0,33,7,21],
    [74.8,0,34,9,20],[77.2,0,33,10,19],[86.2,0,31,12,17],[100,0,30,13,18]],
  '행신 강매':[[0,0,30,13,18.7],[92.2,0,30,13,17.6],[100,0,30,14,18]],
  // At Gangmae the outermost service changes on a curve. Sample every
  // 0.2% of the leg, simplify to 0.66 m tolerance and round outwards.
  '강매 한국항공대':[[0,0,30,14,18],[3.4,0,30,13,17],[6,0,27,12,16],[8.4,0,26,12,17],
    [11.6,0,25,11,17],[16.6,0,24,11,18],[18,0,26,12,18],[19.4,0,29,14,20],
    [23,0,37,22,28],[24.6,0,39,24,30],[26.8,0,40,25,31],[28.4,0,40,24,31],
    [29.6,0,38,23,29],[32,0,32,18,24],[34.2,0,24,11,16],[36.4,0,19,3,8],
    [37,2,19,0,6],[41.4,18,26,0,5],[43.2,23,30,0,6],[46,28,36,0,6],
    [48.2,32,42,0,6],[50.4,34,44,0,6],[52.2,33,43,0,6],[58.2,25,34,0,6],
    [60.6,23,32,0,6],[66.6,28,35,0,6],[74,31,37,0,7],[78.6,28,33,0,7],
    [80.6,25,30,0,6],[83.8,22,27,0,5],[86.2,19,24,0,5],[88.2,18,22,0,5],
    [92.4,16,21,0,5],[100,17,21,0,5]]
}

export function outerRail(c:Course,d:number,side:number){
  if((c.line?.code!=='Kc'&&c.line?.code!=='KcS')||side*c.layoutSign(d)*c.dir!==-1)return 0
  const p=c.before(d),q=c.stations[p.index+1]
  const start=c.dir>0?p:q,end=c.dir>0?q:p
  const samples=corridors[start.stop.name+' '+end.stop.name]
  if(!samples)return 0
  const index=(c.line.code==='Kc'?1:3)+(c.dir<0?1:0)
  const f=100*(d-start.d)/(end.d-start.d)
  if(f<=samples[0][0])return samples[0][index]
  for(let i=1;i<samples.length;i++){
    const a=samples[i-1],b=samples[i]
    if(f<=b[0])return a[index]+(b[index]-a[index])*(f-a[0])/(b[0]-a[0])
  }
  return samples[samples.length-1][index]
}

export function gyeonguiMargin(c:Course,d:number,side:number){
  if(c.line?.code!=='Kc'&&c.line?.code!=='KcS')return
  const p=c.before(d),q=c.stations[p.index+1]
  const start=c.dir>0?p:q,end=c.dir>0?q:p
  const leg=start.stop.name+' '+end.stop.name
  const f=(d-start.d)/(end.d-start.d)
  const shore=side*c.layoutSign(d)*c.dir
  if(shore<0&&outerRail(c,d,side)>7)return {leg,kind:'parallel' as const,start:start.d,length:end.d-start.d,shore}
  if(c.dir<0&&shore>0&&(leg==='대곡 능곡'||leg==='곡산 대곡'||leg==='능곡 행신'&&f<.61))return
  const span=margins[leg]?.find(([a,z,s])=>a<=f&&f<z&&(!s||s===shore))
  if(span)return {leg,kind:span[3],start:start.d,length:end.d-start.d,shore}
}
type Margin=NonNullable<ReturnType<typeof gyeonguiMargin>>

// Centre and heading from the mapped approach to Wollong. Use one fixed
// apron in world metres so the stockpile does not jump between the tracks.
// Stack counts, colours and apron elevation are visual estimates.
function wollong(b:Batch){
  const yaw=-.322,s=Math.sin(yaw),c=Math.cos(yaw),rng=random(623829586)
  const block=(material:string,x:number,y:number,z:number,w:number,h:number,l:number,color:Shade)=>
    b.block(material,-16267-x*c+z*s,23.45+y,-25932+x*s+z*c,w,h,l,color,yaw)
  block('cement',43,-6.5,0,23,13,192,0x837f77)
  const paint=[0x3d6882,0x276873,0xa04d36,0x44689c,0x9c3d2f,0x8b958f]
  for(let i=0;i<14;i++)for(let j=0;j<2;j++){
    if(rng()<.19&&i!==6)continue
    const x=35.5+j*8,z=(i-6.5)*12.9
    const layers=1+Math.floor(rng()*2.35)
    for(let k=0;k<layers;k++){
      const y=1.3+k*2.6,colour=paint[Math.floor(rng()*paint.length)]
      block('paint',x,y,z,2.44,2.59,12.1,colour)
      for(const end of [-1,1]){
        block('steel',x-1.23,y,z+end*5.97,.083,2.6,.14,0x414749)
        block('base',x-1.23,y+end*1.235,z,.069,.12,12,0x454b4c)
      }
      const rib=tint(colour,.71)
      for(let r=-8;r<=8;r++)block('paint',x-1.23,y,z+r*.65,.047,2.35,.14,rib)
      block('base',x-1.26,y+.64,z-4.88,.025,.48,1.44,0xd9ddd7)
      block('base',x-1.26,y+.64,z+5.04,.025,.21,.53,0xe5b755)
    }
  }
}

function cutting(b:Batch,a:number,z:number,side:number,axis:(d:number)=>number,margin:Margin){
  const x=(d:number)=>axis(d)+side*5.65
  const face:ProfilePoint[]=[[0,-.52,.43],[0,.27,.62],[.17*side,1.8,.86],[.46*side,5.64],[.46*side,5.91,.69],
    [1.5*side,5.91,.8],[3.3*side,-12,.54]]
  b.sweep('cement',a,z,face,0xc0beb0,3.1,1.6,x,(d,_x,y)=>
    .94+.05*Math.cos(d*.69)-.11*Math.max(0,Math.sin(d*1.36))*Math.exp(-Math.max(0,5.91-y)*.51))
  b.sweep('cement',a,z,[[.32*side,5.79,.5],[.32*side,6],[.95*side,6],[.95*side,5.79]],0xb6b6ac,1,2,x)
  // A longitudinal drain at the foot of the wall and a weep course
  // break up the tall faces without placing foliage in the clearance.
  b.sweep('cement',a,z,[[-.45*side,-.72],[-.45*side,-.4,.88],[-.34*side,-.4],[-.31*side,-.55,.28],[0,-.55,.28]],0x858274,1,2,x)
  for(let d=Math.ceil(a/4)*4;d<z;d+=4)b.box('base',d,x(d)+side*.015,.56,.067,.115,.14,0x514f49)
  for(const y of [6.44,6.95])b.sweep('steel',a,z,[[.57*side,y],[.57*side,y+.038]],0x747b74,1,2,x)
  for(let d=Math.ceil(a/3)*3;d<z;d+=3){
    b.box('steel',d,x(d)+side*.57,6.47,.061,1.06,.052,0x727877)
    if(d%6===0)b.box('base',d,x(d)+side*.22,2.7,.046,6.15,.04,0x65645c,0,0,-side*.075)
  }
  // OSM footbridge 1424788311. Only one bank owns the cross span.
  const d=margin.start+margin.length*.503
  if(side>0&&d>=a&&d<z){
    const centre=2.2
    b.box('cement',d,centre,7.57,19,.58,3.72,0xa6a59c)
    for(const s of [-1,1]){
      b.box('steel',d+s*1.81,centre,7.67,19,.45,.17,0x53786d)
      b.box('steel',d+s*1.81,centre,8.99,19,.08,.08,0x4e655d)
      for(let i=-9;i<=9;i++)b.box('steel',d+s*1.81,centre+i,8.41,.05,1.16,.05,0x54625e)
      b.box('cement',d,centre+s*8.4,6.56,1.3,1.5,3.56,0x989489)
    }
  }
}

// Replace the generic sloping shoulder and fence where the mapped siding
// or the foot of a retaining wall shares the main line's formation.
export function gyeonguiBank(b:Batch,a:number,z:number,side:number,axis:(d:number)=>number,margin:Margin){
  const cut=margin.kind==='cut'
  const span=cut?5.7:margin.kind==='parallel'?10:14.6
  const profile:ProfilePoint[]=[[1.72,-.31,.61],[2.68,-.42],[3.9,-.51,.87],[span,-.75,.68],[span+5,-13,.36]]
  if(margin.kind==='parallel')profile.pop()
  b.sweep('stone',a,z,profile.map(([x,y,k])=>[x*side,y,k]),cut?0x988c7d:0x867969,2.1,2.5,axis,
    undefined,false,undefined,0,bankFoot(b,axis))
  if(margin.kind==='parallel'){
    const stretch=(d:number)=>Math.max(3,outerRail(b.course,d,side)+5-Math.abs(axis(d))-span)
    const shoulder=(d:number)=>axis(d)+side*span
    b.sweep('stone',a,z,[[0,-.75,.68],[side*.46,-.88,.57],[side,-3.2,.48],[side*1.25,-13,.36]],
      0x867969,2.1,2.5,shoulder,undefined,false,stretch,0,bankFoot(b,shoulder,stretch))
  }
  const q=side*2.74
  b.sweep('cement',a,z,[[q-.21,-.44],[q-.21,-.25],[q+.21,-.25],[q+.21,-.44]],0xa8a69c,1,2,axis)
  for(let d=Math.ceil(a/1.54)*1.54;d<z;d+=1.54)b.box('base',d,axis(d)+q,-.247,.42,.017,.022,0x5c5b52)
  if(cut)cutting(b,a,z,side,axis,margin)
  const yard=margin.start+margin.length*.825
  if(margin.leg==='파주 월롱'&&margin.shore===1&&a<=yard&&yard<z)wollong(b)
}
