import type {Course} from '../course.ts'

/** Only the inbound platforms at Jangam and the two Incheon termini. */
export function terminalSystem(c:Course):'ATS'|'ATC'|undefined{
  const code=c.stations.at(-1)?.stop.code
  if(c.dir===-1&&c.line.code==='K7'&&code==='709')return 'ATC'
  if(c.dir===1&&(c.line.code==='K1'&&code==='161'||c.line.code==='Kd'&&code==='K272'))return 'ATS'
}
