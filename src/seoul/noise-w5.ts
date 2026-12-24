import type {NoiseRow} from './noise.ts'
import {rows as gyeongchun} from './noise-w3.ts'

// Window view on the river side, Yongsan to Eungbong, July 2021. Distances
// are scaled from the running time and may be 100 m out.
// See docs/seoul-station-survey.md.
export const riverside:NoiseRow[]=[
  ['Kc','용산','이촌',.215,.3,1,'lowFence'],
  ['Kc','용산','이촌',.485,.59,1,'ivyWall'],
  ['Kc','용산','이촌',.895,.955,1,'mint'],
  ['Kc','이촌','서빙고',.03,.075,1,'concrete'],
  ['Kc','이촌','서빙고',.08,.165,1,'ivyHung'],
  ['Kc','이촌','서빙고',.165,.235,1,'ivyHedge'],
  ['Kc','서빙고','한남',.395,.51,1,'lowFence'],
  ['Kc','서빙고','한남',.525,.68,1,'ivyBank'],
  ['Kc','서빙고','한남',.68,.755,1,'ivyFence'],
  ['Kc','서빙고','한남',.775,.855,1,'concrete'],
  ['Kc','서빙고','한남',.865,.955,1,'lowFence'],
  ['Kc','한남','옥수',.085,.279,1,'ivyFence'],
  ['Kc','한남','옥수',.285,.425,1,'twinRail'],
  ['Kc','한남','옥수',.548,.602,1,'whiteRail'],
  ['Kc','한남','옥수',.79,.86,1,'bars'],
  ['Kc','옥수','응봉',.03,.25,1,'bars'],
  ['Kc','옥수','응봉',.28,.43,1,'lowFence']
]

// Yangwon from the houses west of it, with the hill of the Mangu tunnel
// behind it (Commons: Jungang_Line_Yangwon_Station_1 and _2): leaning
// tan boards towards the road, green boards farther out, and creeper over the
// screen on the other side. How far they run from the station is an estimate.
export const approach:NoiseRow[]=[
  ['Kc','망우','양원',.72,.79,-1,'pale'],
  ['Kc','망우','양원',.79,.95,-1,'tan'],
  ['Kc','망우','양원',.72,.95,1,'ivy']
]

// Gyeongchun trains use the tracks of this line from 600 m past Cheongnyangni
// to 450 m past Jungnang, so the walls read from their cab view stand here as
// well. The two lines then part. The southern wall stays beside this one,
// and the coloured boards in the north are beyond the other tracks.
export const shared:NoiseRow[]=[
  ...gyeongchun.filter(([,a,b])=>a+b==='청량리회기'||a+b==='회기중랑').map(([,...row]):NoiseRow=>['Kc',...row]),
  ['Kc','중랑','상봉',.113,.379,-1,'ribBeige'],
  ['Kc','중랑','상봉',.113,.69,1,'ribWall'],
  ['Kc','중랑','상봉',.407,.59,-1,'mosaic']
]

// The line runs on ballast at ground level here. Grass and scrub begin at
// the shoulder without a cable trough or a railing.
const legs=['용산 이촌','이촌 서빙고','서빙고 한남','한남 옥수','옥수 응봉']
export const scrubLeg=(from:string,to:string)=>legs.includes(from+' '+to)

// Low banded panels on the Ansan viaduct, from the ground beside it.
// Commons: Jungang_Station_02, Gojan_Station_13, Gojan_Station_15 and
// Gojan_Station_16. The photographs show the approaches of both stations on
// both sides. How far the panels run between them is an estimate.
// The Suin–Bundang Line uses the same tracks.
const ansan:[from:string,to:string,start:number,end:number][]=[
  ['한대앞','중앙',.62,1],
  ['중앙','고잔',0,1],
  ['고잔','초지',0,.45]
]
export const viaduct:NoiseRow[]=['K4','Kd'].flatMap(line=>ansan.map(([a,b,s,e]):NoiseRow=>[line,a,b,s,e,0,'ansanBands']))
