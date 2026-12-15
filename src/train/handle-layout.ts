export type HandleLayout='single'|'twin'

// Use the two-digit formation, independent of whether the 0 or 9 cab leads.
// 311x01–82 https://zetawiki.com/wiki/한국철도공사_311000호대·312000호대_전동차
// 321x01–14 https://seore.org/w/한국철도공사%20321000호대%20전동차
// 351 1–4차 https://d.namu.moe/w/한국철도공사%20351000호대%20전동차/차호별%20상세설명
export function handleLayout(code:string,vehicle?:string):HandleLayout {
  const line=code.slice(0,2)
  // Kd defaults to the historical 351017. Other selectable defaults have a
  // combined controller (or a virtual one in the driverless front lounge).
  const number=vehicle||(line==='Kd'?'351017':'')
  if(line==='K1'&&(number==='5111'||number==='5011'))return 'twin'
  if(!/^\d{3}[09]\d{2}$/.test(number))return 'single'
  const set=Number(number.slice(-2))
  const series=number.slice(0,3)
  const last=line==='K1'&&series==='311'?82:line==='Kc'&&series==='321'?14:
    line==='Kd'&&series==='351'?28:0
  return set>0&&set<=last?'twin':'single'
}

// Metres in the local desk frame, relative to the driver's centreline.
export const powerPivot={x:-.315,z:.893,height:.839}
export const brakePivot={x:.244,z:.856,height:.793}

/** Signed radians. Forward is -Z, so +X pitch draws a vertical grip towards
 * the driver. Both rotary arms start at +X and sweep about -Y instead.
 * Scale their travel to the simulator's five power / eight service steps. */
export function handleAngle(layout:HandleLayout,notch:number,brake=false):number {
  const n=Math.max(-9,Math.min(5,notch))
  if(layout==='single')return n*.069
  return brake ? .37+Math.min(0,n)*.194 : .28-Math.max(0,n)*.248
}
