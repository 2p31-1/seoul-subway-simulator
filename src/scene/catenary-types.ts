import type {Course} from '../course.ts'
import {platformReach} from './turnout.ts'

// SR 도시철도 시스템 일반 §7.2.1.2.1
// (https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=188) distinguishes
// steel tube, H-section and built-up steel masts, beams and drop supports.
// The video times below identify sample locations. Intervening spans and
// related corridors use the same families as an approximation.
export type SupportType='low'|'urban'|'han-bank'|'lattice'|'crossbeam'|'gyeongin'|'concrete'|'tube'|'airport'

export function supportType(c:Course,d:number):SupportType{
  const line=c.line.code
  if(!line||!c.track)return 'low'
  const h=c.track.han
  if(h){
    const south=(d-h.south)*c.dir
    // Noryangjin curve, 11Lu96qJOYE 352–358 s and vVKWyFbRGKY 3860 s.
    // Separate portals over the running pairs. The truss and the station
    // footbridge need a lower feeder than the uncovered approach.
    if(south>0&&(h.noryangjin-d)*c.dir>184)return 'han-bank'
    if(south<=0&&(d-h.north)*c.dir>=0)return 'low'
  }
  const st=c.nearest(d),id=st.stop.code
  const open=Math.abs(d-st.d)>platformReach(c,st,d-st.d)+20
  if(line.startsWith('K1')){
    if(!open)return 'low'
    // Gyeongin: overhead truss (vVKWyFbRGKY 2305 s). Gyeongbu:
    // multiple feeder frames over the four tracks (S9hQu2RW5nw 5150 s).
    if(/^P1[45]/.test(id)&&st.parallel)return 'crossbeam'
    if(+id>=142&&+id<=161)return 'gyeongin'
    // Gyeongwon: lattice poles near Uijeongbu, round masts on the
    // Banghak section. vVKWyFbRGKY 6850 / 5530 / 8970 s.
    if(+id>=107&&+id<=112)return 'lattice'
    if((+id>=113&&+id<=123)||id.startsWith('P'))return 'concrete'
    return 'low'
  }
  // The Ansan corridor is shared by Lines 4 and Suin–Bundang.
  // Xb9Mz3hb3k0 1570 s, Rtw5IQgPVdw 560/805 s, y1SC3C0GhiI 1180 s.
  if((line==='K4'&&+id>=443)||(line==='Kd'&&+id.slice(1)>=251))return open?'concrete':'low'
  if(open&&tubePortal(c,d))return 'tube'
  // Trusses on round columns over the wider stations of the Gyeongui line
  // (27025, 27568, 43380 and 26731).
  if(/^Kc/.test(line)&&open&&/^K(31[6-9]|32\d|33\d)$/.test(id))return 'tube'
  if(/^K[ci]/.test(line)&&open&&st.siding)return 'crossbeam'
  // Jungang line beyond Hoegi: plain grey tubes beside each
  // road (photographs 25100, 1970 and 33550). The stretches
  // between the photographed stations are taken to be the same.
  if(/^Kc/.test(line)&&open&&/^K(11[89]|12\d)$/.test(id))return 'tube'
  if(/^K[fh]/.test(line)&&open)return 'tube'
  // Riverside section, Yongsan to Eungbong. Laced steel poles on the cab
  // window of Xh5pBU8MKYw at 3:46–8:20. Round poles in between are not split out.
  if(/^KcS?$/.test(line)&&open&&/^K11[1-5]$/.test(id))return 'lattice'
  // AREX Susaek. JE5gdh1exTA 25–85 s shows round poles alongside the
  // barrier. Cap arms and the larger junction portal are interpolated.
  if(line==='Ke'&&open&&!c.track.water?.some(([a,z])=>a<=d&&d<=z))return 'airport'
  // Elevated Line 2 and Seoul Metro Line 3, gPu-4oOsXZc 80 s and
  // -9OR7YaHIpM 82 s. A shallow lattice span above the pair.
  if(/^K[2347]/.test(line))return 'urban'
  return 'low'
}

/** Jungang line from Dosim to Jipyeong: one steel tube spans the roads instead
 * of a truss (photographs 25830, 427, 28750, 25296 and 1970, Dosim itself is
 * an assumption). So it does at Korea Aerospace University (27187), Neunggok
 * (27940, 41497), Ilsan (46879) and Uncheon (31404). */
export function tubePortal(c:Course,d:number){
  return /^Kc/.test(c.line.code)&&/^K(12[7-9]|13[0-8]|318|321|326|336)$/.test(c.nearest(d).stop.code)
}

export function feederHeight(type:SupportType){
  switch(type){
    case 'crossbeam':case 'han-bank':return 7.67
    case 'lattice':case 'concrete':case 'tube':case 'airport':return 7.48
    default:return 6.02
  }
}
