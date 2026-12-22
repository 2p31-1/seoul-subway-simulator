import type {NoiseRow} from './noise.ts'

// Window view on the river side, Yongsan to Eungbong, July 2021. Distances
// are scaled from the running time and may be 100 m out.
// See docs/seoul-station-survey.md.
export const rows:NoiseRow[]=[
  ['Kc','용산','이촌',.215,.3,1,'wireFence'],
  ['Kc','용산','이촌',.485,.59,1,'ivyWall'],
  ['Kc','용산','이촌',.895,.955,1,'mint'],
  ['Kc','이촌','서빙고',.03,.075,1,'concrete'],
  ['Kc','이촌','서빙고',.08,.235,1,'ivyWall'],
  ['Kc','서빙고','한남',.395,.51,1,'wireFence'],
  ['Kc','서빙고','한남',.525,.68,1,'ivyBank'],
  ['Kc','서빙고','한남',.68,.755,1,'ivyFence'],
  ['Kc','서빙고','한남',.775,.855,1,'concrete'],
  ['Kc','서빙고','한남',.865,.955,1,'wireFence'],
  ['Kc','한남','옥수',.085,.279,1,'ivyFence'],
  ['Kc','한남','옥수',.285,.425,1,'twinRail'],
  ['Kc','한남','옥수',.548,.602,1,'whiteRail'],
  ['Kc','한남','옥수',.79,.86,1,'bars'],
  ['Kc','옥수','응봉',.03,.25,1,'bars'],
  ['Kc','옥수','응봉',.28,.43,1,'wireFence']
]

// The line runs on ballast at ground level here. Grass and scrub begin at
// the shoulder without a cable trough or a railing.
const legs=['용산 이촌','이촌 서빙고','서빙고 한남','한남 옥수','옥수 응봉']
export const scrubLeg=(from:string,to:string)=>legs.includes(from+' '+to)
