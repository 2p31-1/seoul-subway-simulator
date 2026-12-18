// 도로 사례가 함께 쓰는 도로망과 가짜 지형.
import {unzip} from '../../../../src/city.ts'
let roads
export const streets=async()=>roads??=JSON.parse(new TextDecoder().decode(await unzip('./data/seoul-streets.bin')))[0]
// 높이와 한계를 식으로 둔다. Rust의 road_grade 시험에 같은 식이 있다.
export const ground=(x,z)=>14+Math.floor(x/64)%7*.83+Math.floor(z/96)%5*1.17+.001*(x%64)
export const land={ground,roadBase:ground,water:(x,z)=>Math.floor(x/32)%11===0&&Math.floor(z/32)%7===0,
  onTrack:(x,z,w)=>Math.floor((x+w)/90)%13===3}
export const clearance={floor:(x,z)=>Math.floor(x/170)%5===1?16+Math.floor(z/210)%4*3.1:-Infinity}
// 보정이 있는 두 길과 여러 성격의 동네.
export const cells=[...[23,24,25,26,27,28,29,30].flatMap(i=>[7,8,9,10].map(j=>[i,j])),
  ...Array.from({length:12},(_,i)=>[i-19,23]),...Array.from({length:12},(_,i)=>[i-19,22]),
  [14,-25],[1,-2],[-15,14],[17,30],[-80,-49],[124,-25]]
