import text from '../native/metal/src/ui/native/report.json' with {type:'json'}

// A problem is told on GitHub, in the browser of the player. The address and
// the words are in report.json, which the app reads too: see
// native/metal/src/play/report.rs.
const order=['app','device','system','browser','line','bound','station','view','sound'] as const
export type Facts=Partial<Record<typeof order[number],string>>
export type Words=typeof text.ko
export const words:Record<'ko'|'en'|'ja',Words>={ko:text.ko,en:text.en,ja:text.ja}

/** The page for a new issue, filled in. Facts which are not known are left out. */
export function reportAddress(w:Words,facts:Facts){
  const title=[w.title+':',facts.line,facts.bound].filter(Boolean).join(' ')
  // The description of the sound has no fixed length.
  const rows=order.filter(k=>facts[k]).map(k=>`- ${w.fields[k]}: ${[...facts[k]!].slice(0,300).join('')}`)
  const body=`### ${w.what}\n\n\n\n### ${w.how}\n\n\n\n### ${w.about}\n${rows.join('\n')}\n`
  return `${text.address}?title=${encodeURIComponent(title)}&body=${encodeURIComponent(body)}`
}

/** What kind of device this is. Browsers hide the version of some systems
 *  behind a fixed one, which is left out. */
export function device(agent:string,fingers:number):Pick<Facts,'device'|'system'|'browser'>{
  const find=(e:RegExp)=>e.exec(agent)?.[1]?.replaceAll('_','.')
  const apple=find(/ OS ([\d_]+) like Mac/),android=find(/Android ([\d.]+)/)
  // An iPad says that it is a Mac.
  const kind=/iPhone/.test(agent)?'iPhone':/iPad/.test(agent)||/Macintosh/.test(agent)&&fingers>1?'iPad':
    /Macintosh/.test(agent)?'Mac':/Android/.test(agent)?(/Mobile/.test(agent)?'Android phone':'Android tablet'):/Windows|CrOS|Linux/.test(agent)?'PC':undefined
  const system=kind==='iPhone'?'iOS'+(apple?' '+apple:''):kind==='iPad'?'iPadOS'+(apple?' '+apple:''):kind==='Mac'?'macOS':
    android?'Android'+(/Android 10; K\)/.test(agent)?'':' '+android):/Windows/.test(agent)?'Windows':/CrOS/.test(agent)?'ChromeOS':/Linux/.test(agent)?'Linux':undefined
  const names=[['Edge',/Edg(?:A|iOS)?\/(\d+)/],['Whale',/Whale\/(\d+)/],['Samsung Internet',/SamsungBrowser\/(\d+)/],['Opera',/OPR\/(\d+)/],
    ['Firefox',/(?:Firefox|FxiOS)\/(\d+)/],['Chrome',/(?:Chrome|CriOS)\/(\d+)/],['Safari',/Version\/([\d.]+).*Safari/]] as const
  const browser=names.map(([name,e])=>[name,find(e)]).find(b=>b[1])
  return {device:kind,system,browser:browser?.join(' ')}
}
/** Volume, state of the output and number of voices. */
export function soundState(w:Words,p:{muted:boolean;volume:number},audio?:AudioContext,voices?:SpeechSynthesisVoice[]){
  const korean=voices?.filter(v=>v.lang.startsWith('ko')).length
  return [p.muted?w.muted:`${w.volume} ${Math.round(p.volume*100)}%`,audio?.state,voices&&`음성 ${voices.length}(한국어 ${korean})`].filter(Boolean).join(' · ')
}
