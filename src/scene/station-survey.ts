import observations from '../../native/metal/src/port/data/station-survey.json' with {type:'json'}

// Missing observations preserve the station's existing model. A line name
// or a station name alone would also change unrelated transfer platforms.
type ColorField='postColor'|'fascia'|'beam'|'band'|'base'|'ceiling'|'tile'|'floor'
type Fixtures={
  brace?:boolean
  louver?:boolean
  mesh?:boolean
  lights?:'line'|'cross'|'along'|'panel'|'disc'|'flood'|'dash'
  /** The row over the doors is one unbroken strip, whatever the others are. */
  edgeStrip?:boolean
}
type Observation=Fixtures & Partial<Record<ColorField,string>> & {
  route:string
  id:string
  post?:'round'|'square'
}
export type Survey=Readonly<Fixtures & Partial<Record<ColorField,number>> & {round?:boolean}>

function color(s?:string){return s===undefined?undefined:parseInt(s.slice(1),16)}

const stations=new Map<string,Survey>()
for(const row of observations as Observation[]){
  stations.set(row.route+'/'+row.id,{
    round:row.post===undefined?undefined:row.post==='round',
    postColor:color(row.postColor),fascia:color(row.fascia),beam:color(row.beam),
    band:color(row.band),base:color(row.base),ceiling:color(row.ceiling),
    tile:color(row.tile),floor:color(row.floor),brace:row.brace,louver:row.louver,
    mesh:row.mesh,lights:row.lights,edgeStrip:row.edgeStrip
  })
}
export function stationSurvey(route:string,id:string):Survey{
  return stations.get(route+'/'+id)??{}
}
