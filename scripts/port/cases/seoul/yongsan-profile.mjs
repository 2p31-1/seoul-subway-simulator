import {yongsanProfile} from '../../../../src/seoul/yongsan-profile.ts'
// 두 역이 나란한 경우의 양방향, 떨어져 있거나 하나만 있는 경우, 고개 뒤에 점이 없는 경우.
const path=[[-824.2,3388.5,0],[-823,3395.1,9],[-810.4,3412,18],[-795.9,3440.5,40],[-799.2,3441.9,50],[-700,3400,60],[-824.2,3387,70]]
const names=['남영','용산','효창공원앞','공덕'],distances=[0,1500,3010.7,4200]
const points=d=>d.map((v,i)=>[v,20+i*1.7,89])
const run=(labels,list,profile=points(list),road=path)=>()=>{
  const input={labels,distances:list,profile:structuredClone(profile),path:road&&structuredClone(road)}
  const p=structuredClone(profile),q=road?structuredClone(road):undefined
  yongsanProfile(p,labels.map(name=>({name})),list,q)
  return {input,output:{profile:p,path:q??null}}
}
export default {
  out:run(names,distances),back:run(names.toReversed(),distances.map(d=>4200-d).toReversed()),bare:run(names,distances,points(distances),null),
  apart:run(['용산','이촌','효창공원앞'],[0,900,2000]),alone:run(['용산','이촌'],[0,900]),
  unmatched:run(names,distances,points([0,1500,4200])),last:run(['용산','효창공원앞'],[0,300])
}
