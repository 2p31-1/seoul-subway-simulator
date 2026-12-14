import type {Preferences} from '../ui.ts'

export type Weather='clear'|'cloudy'|'rain'|'snow'|'fog'
export const weatherNames:Record<Weather,string>={clear:'맑음',cloudy:'흐림',rain:'비',snow:'눈',fog:'안개'}
const kst=9*3600000
const valid=/^([01]\d|2[0-3]):[0-5]\d$/
export function validTime(s:string){return valid.test(s)}
export function kstMinutes(now:number){return new Date(now+kst).toISOString().slice(11,16)}

// Clock offset is local to a ride. Replacing it while paused never changes
// physics, scheduled calls, or traffic conflicts. Simulation time includes
// acceleration of the clock and excludes time spent in menus.
export function environmentalStart(p:Pick<Preferences,'time'|'light'>,elapsed:number,now:number,service?:number){
  const at=validTime(p.time)?p.time:({day:'12:00',dusk:'18:00',night:'22:00',real:''})[p.light]
  if(!at)return service===undefined?now-elapsed*1000:(service-32400)*1000
  const [hour,minute]=at.split(':').map(Number)
  return Math.floor((now+kst)/86400000)*86400000-kst+((hour*60+minute)*60-elapsed)*1000
}
export function environmentKey(p:Preferences){
  return [p.light,p.time,p.weather,p.terrain,p.roads,p.cars,p.passengers,p.quality].join('/')
}
