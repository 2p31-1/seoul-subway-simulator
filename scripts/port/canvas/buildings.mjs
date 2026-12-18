// 외벽 창문 시트 두 장과 노량진수산시장 간판. 시트는 색(0), 거친 결(1), 불빛(2) 순서로 만들어진다.
import {Batch} from '../../../src/scene/geometry.ts'
import {Surfaces} from '../../../src/scene/materials.ts'
import {seoulFacade} from '../../../src/scene/seoul-facades.ts'
import {noryangjinMarket} from '../../../src/scene/seoul-landmarks.ts'
export default ({capture})=>{
  const kit=new Surfaces(),b=new Batch({line:{code:'K1'},layoutSign:()=>1},kit)
  capture('facades',()=>seoulFacade(kit,'dusk'))
  capture('market',()=>noryangjinMarket(b,10,'day'))
}
