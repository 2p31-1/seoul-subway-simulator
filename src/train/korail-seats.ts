// KORAIL's May 2022 renewal order, 450 → 480 mm
// https://info.korail.com/info/selectBbsNttView.do?bbsNo=199&key=911&nttNo=15924
const original={count:7,pitch:.45} as const
const renewed={count:6,pitch:.48} as const

/** Long seats between doors. The end bays have three places in both fleets. */
export function korailBench(number:string){
  return number==='312025'?renewed:original
}
