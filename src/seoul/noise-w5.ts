import type {NoiseRow} from './noise.ts'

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
export const rows:NoiseRow[]=['K4','Kd'].flatMap(line=>ansan.map(([a,b,s,e]):NoiseRow=>[line,a,b,s,e,0,'ansanBands']))
