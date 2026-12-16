import type {TrainSpec} from './fleet.ts'
import {korailBench} from './korail-seats.ts'

// Car-centred coordinates. K2S and K2D have the same fleet code as K2,
// so match both cab ends of the train when choosing a furnishing scheme.
type Stock=Pick<TrainSpec,'code'|'number'>
type Trim='legacy'|'bucket'|'regional'|'rotem'|'moulded'|'stainless'|'nine'|'incheon'|'ic2'|'dx'|'gtx'|'seohae'
type Saloon={
  trim:Trim
  count:number
  pitch:number
  seat:number
  priority:number
  strap:number
  aisle:number
  border:number
  stripe:number
  width:number
}
const seven={count:7,pitch:.45}
const six={count:6,pitch:.48}
const railBlue:Saloon={...seven,trim:'legacy',seat:0x376898,priority:0x9e3447,strap:0xea612d,
  aisle:0x507aa7,border:0xb2b5ac,stripe:0xadb0ac,width:.473}
const regional:Saloon={...railBlue,trim:'regional',seat:0x23386d,strap:0x6e2630,
  aisle:0x405176,border:0xb4b7b2,stripe:0x616776,width:.52}
const rotem:Saloon={...seven,trim:'rotem',seat:0x2a6899,priority:0x6e4959,strap:0x32a756,
  aisle:0x54b588,border:0xb7b7b0,stripe:0x508c60,width:.548}
const steel:Saloon={...seven,trim:'stainless',seat:0xc2beb8,priority:0xc2beb8,strap:0xe5e3d9,
  aisle:0x8698a2,border:0x68767d,stripe:0x708444,width:.805}
const newMetro:Saloon={...six,trim:'moulded',seat:0x203a68,priority:0xf6a02d,strap:0x999d99,
  aisle:0xc4c4bf,border:0x878c91,stripe:0x368451,width:.562}
// Colour and trim are visual matches to these series, including sister
// sets. Interior refurbishments and equipment placement vary between cars.
// 2: https://2427junction.com/61a-2212kr.jpg and https://youtu.be/B33AjuvCv4U?t=7
// 3: https://www.khan.co.kr/article/202202141014001
// 4: https://www.koddi.or.kr/webzine/didimdol/vol302/page02-04.html
// 6–8: https://2427junction.com/1706koreaseoul.jpg (also 1602 and 1808)
// 9: https://2427junction.com/koreaseoulmetro9car1.html and https://youtu.be/slH4gvA0DuM?t=86
// KORAIL: https://youtu.be/4-ifhbEqvrk?t=16 and https://2427junction.com/61a-1bu07.jpg,
// 61a-1gc25.jpg, 61a-1gg09.jpg. DX: https://2427junction.com/61a-7d129.jpg
const plans:Record<string,Saloon>={
  K2:rotem,
  K3:{...newMetro,seat:0xf3dee1,aisle:0xc1c6c8,border:0x909798,stripe:0xea762f},
  K4:{...newMetro,seat:0x92b2eb,aisle:0x83b9f3,border:0x9ba0a2,stripe:0x328ccd},
  K6:{...steel,strap:0xd4d4ce,stripe:0xa5714c},
  K7:steel,
  K8:{...steel,stripe:0xba4560},
  K9:{...seven,trim:'nine',seat:0xa1a1a0,priority:0x948781,strap:0xeebe12,
    aisle:0x80817e,border:0x757673,stripe:0xa99865,width:.548},
  Ka:{...regional,count:6,trim:'incheon',seat:0x203974,priority:0x344177,strap:0xd7d8cd,
    aisle:0x77a9c6,border:0xb8bcbc,stripe:0x5094a9,width:.718},
  Kb:{...regional,count:6,trim:'ic2',seat:0x1695b0,priority:0x94bc3c,strap:0x1e88aa,
    aisle:0x909d9d,border:0x757f84,stripe:0x6c8582,width:.626},
  Kc:regional,
  Kd:{...railBlue,seat:0x284988,strap:0x8a3538,aisle:0xa9aeae,border:0x8b929b,stripe:0xd5ac22},
  Kf:{...regional,seat:0x357955,strap:0x1b5b87,aisle:0xa4aba6,border:0x737978,stripe:0x849b8f},
  Kg:{...regional,trim:'dx',seat:0x365d9b,priority:0xc37a41,strap:0xdadbd6,
    aisle:0x32679f,border:0x316198,stripe:0x464a50,width:.719},
  Kh:{...regional,seat:0xa46862,priority:0xb29c72,strap:0xd1d1cf,
    aisle:0xc0b6a8,border:0x5d5b63,stripe:0x9ba09d},
  // Dawonsys second batch, sister set 391011. https://youtu.be/1yh72JFsMAk?t=115
  Ki:{...regional,...six,trim:'seohae',seat:0x65a88a,priority:0x569977,strap:0xb4d849,
    aisle:0xcccac8,border:0x8c8f94,stripe:0x469b7b,width:.551},
  // 3,784 mm including the individual armrests, with a clear 480 mm per seat.
  // https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/13-3.jpg
  Ko:{count:7,pitch:3.784/7,trim:'gtx',seat:0x6faacb,priority:0x8cb3c4,strap:0x1a5166,
    aisle:0x989599,border:0x454346,stripe:0xb42c78,width:.851}
}
const firstSeries:Record<string,Saloon>={
  '5111':{...railBlue,strap:0x6c2530,seat:0x2b4d8a,stripe:0x9e3f30},
  // Blue back inserts in sister set 312010: https://youtu.be/ZfjsjW0wwio?t=3
  '312014':{...railBlue,...korailBench('312014'),trim:'bucket',seat:0x455fbc,
    strap:0xadb1b0,aisle:0x959498,border:0x88888c,stripe:0x58616e,width:.582},
  '312025':{...railBlue,...korailBench('312025'),trim:'bucket',seat:0xbabdbb,
    strap:0xc8cdcc,aisle:0x7e8d9c,border:0x91a0a9,stripe:0x2d537a,width:.582}
}

export function saloonProfile(f:Stock):Saloon|undefined{
  if(f.code==='K1')return firstSeries[f.number]??railBlue
  if(f.code==='K2'&&/^2[05]45$/.test(f.number))return newMetro
  return plans[f.code]
}

// Seoul Metro marks BOTH ends of the same centre row, distinct from the
// short protected banks at each end. X+ is the representative car side.
// https://news.seoul.go.kr/traffic/archives/27958
// https://news.seoul.go.kr/traffic/archives/13937
// On KORAIL and other suburban stock the diagonal side is an estimate.
export function maternitySeat(plan:Saloon,side:number,mid:number,place:number){
  if(plan.trim==='gtx'||plan.trim==='ic2')return mid*side>0&&place===(side===1?plan.count-1:0)
  if(Math.abs(mid)>.01)return false
  if(plan.trim==='moulded'||plan.trim==='rotem'||plan.trim==='stainless')
    return side===1&&(place===0||place===plan.count-1)
  return place===(side===1?0:plan.count-1)
}

/** side is the model's local X sign and place starts at the lowest local Z.
 * Pass the bench centre in metres and flag the short banks beyond the doors. */
export function seatKind(f:Stock,side:number,mid:number,place:number,priority=false):'regular'|'maternity'|'priority'{
  if(priority)return 'priority'
  if(f.code==='Ke')return Math.abs(mid)>2&&side*mid>0&&place===(side<0?0:5)?'maternity':'regular'
  if(f.code==='K5')return side===1&&Math.abs(mid)<1&&(place===0||place===5)?'maternity':'regular'
  const plan=saloonProfile(f)
  if(plan&&maternitySeat(plan,side,mid,place))return 'maternity'
  if(plan?.trim==='dx'&&(side>0?place<2:place>=plan.count-2))return 'priority'
  return 'regular'
}

/** Keep the original substrate under the applied seat films on older
 * stainless cars. Pink locations carry the floor and back decals as well.
 * https://news.seoul.go.kr/traffic/archives/27958
 * Tints are visual estimates, not factory paint codes. */
export function seatColour(plan:Saloon,kind:'regular'|'maternity'|'priority'){
  if(kind==='regular')return plan.seat
  if(kind==='priority')return plan.priority
  switch(plan.trim){
    case 'bucket':return 0xde5786
    case 'seohae':return 0xbe337e
    case 'nine':return 0xc25879
    case 'gtx':return 0xc45d84
    case 'moulded':return 0xdc296b
    case 'stainless':return 0xe982a8
    case 'rotem':return 0xd15186
    default:return 0xc34e7d
  }
}

// On line 3 both end seats of the designated bank are 510 mm wide.
// The middle four seats and the stanchion positions stay on a 480 mm pitch.
// https://www.khan.co.kr/article/202202141014001
export function mouldedSeat(f:Stock,side:number,mid:number,i:number,priority=false){
  const plan=saloonProfile(f)!,count=priority?3:plan.count
  const pink=!priority&&maternitySeat(plan,side,mid,i)
  const extra=pink&&f.code==='K3'?.03:0
  const z=mid+(i-(count-1)/2)*plan.pitch+(i===0?-extra:extra)*.5
  return {z,pitch:plan.pitch+extra,pink}
}

export function doorMonitor(f:Stock){
  const style=saloonProfile(f)?.trim
  return f.code==='K5'||style==='stainless'||style==='moulded'||style==='nine'||style==='dx'||style==='gtx'||style==='ic2'||style==='seohae'
}

// Light rail seats occupy shorter and sometimes asymmetric bays. The same
// values are used by the seat builder and by the seated passenger placement.
type LightRail={count:number,pitch:number,seat:number,strap:number,deck:number}
const lightRail:Record<string,LightRail>={
  Kj:{count:3,pitch:.456,seat:0x274977,strap:0xcdd0c3,deck:0x737979},
  Kk:{count:15,pitch:.45,seat:0xbfc1bd,strap:0xdcdfd9,deck:0x787d7d},
  Kl:{count:8,pitch:.45,seat:0x7192af,strap:0xcad945,deck:0x575963},
  Km:{count:8,pitch:.448,seat:0x825e4b,strap:0xe0dfd3,deck:0xbeb9ac},
  Kn:{count:8,pitch:.45,seat:0x4874aa,strap:0xf3efeb,deck:0x809395},
  Kp:{count:8,pitch:.45,seat:0x203052,strap:0x283c64,deck:0xa7aaa9}
}
export function lightRailProfile(code:string):LightRail|undefined{
  return lightRail[code]
}

export function hasLongBench(code:string,side:number,mid:number,reverse=false){
  if(code==='Kj')return mid*side>=0
  // A reversed maglev car swaps the transverse seats into the opposite
  // half of the anchor. The VAL's diagonal arrangement is symmetric.
  return code!=='Kp'||(reverse?side>0:side<0)
}

// Use the centre of a real cushion. On even banks the divider is directly
// on the car centre line. A VAL has an offset standing ledge on one side.
export function passengerSeat(f:TrainSpec,car:number,preferred:number){
  const reverse=car===f.count-1
  const bench=saloonProfile(f)??lightRailProfile(f.code)
  let mid=f.doors.length===3?(f.doors[1]+f.doors[2])/2:0
  let side=preferred
  if(!hasLongBench(f.code,side,mid,reverse)){
    if(mid)mid=-mid
    else side=-side
  }
  return {side,z:mid-(bench&&bench.count%2===0?bench.pitch/2:f.code==='K5'?.24:0)}
}
