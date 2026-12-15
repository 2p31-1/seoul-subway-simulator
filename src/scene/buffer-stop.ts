import type {Course} from '../course.ts'

// Distances from each stop_position to the end of its own running road,
// projected from OSM. The figures describe the simplified game alignment.
// A scheduled short turn or the end of timetable data is not a track end.
export function bufferStop(c:Course):number|undefined{
  const last=c.stations.at(-1)
  if(!last)return
  let reach:number
  switch(c.line.code){
    case 'K1':
      if(c.dir!==1||last.stop.code!=='161')return
      reach=118.2 // Track 1 after centring the formation, node 2394400586
      break
    case 'K9':
      if(c.dir!==-1||last.stop.code!=='901')return
      reach=103.1 // Gaehwa, way 551414364 to node 2351052961
      break
    case 'Kd':
      if(c.dir!==1||last.stop.code!=='K272')return
      reach=121.1 // Incheon underground, way 846867974 to 5910775270
      break
    case 'Kk':
      if(c.dir!==-1||last.stop.code!=='Y110')return
      reach=13.2 // Giheung, way 1026259145 to 5892827672
      break
    case 'KjD':
      if(c.dir!==1||last.stop.code!=='임시')return
      reach=22.3 // U Line temporary platform, ways 1026054237/43 to 6385356935
      break
    default:return
  }
  const overrun=reach-c.halfTrain
  if(overrun>0&&overrun<Math.min(120,c.halfTrain+20))return last.d+overrun
}

// The buffers behind a departing train at Gaehwa are scenery only.
// The return alignment starts at the other platform (OSM 1162781117).
export function bufferSite(c:Course){
  const hit=bufferStop(c)
  if(hit!==undefined)return {face:hit+c.halfTrain,dir:1}
  const first=c.stations[0]
  if(c.line.code==='K9'&&c.dir===1&&first?.stop.code==='901')return {face:first.d-105,dir:-1}
}
