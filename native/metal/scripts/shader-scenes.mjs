// The poses and drives for examples/shaders.rs, as one list.
// node scripts/shader-scenes.mjs [id ...] > scenes.json
import {loadDrives} from '../../../scripts/parity/motion-drives.mjs'
import {loadPoses} from '../../../scripts/parity/poses.mjs'

const ids=process.argv.slice(2)
// Panels and menus draw no shader of the scene. A pose and a drive may share a name.
const poses=(await loadPoses()).filter(p=>!p.screen).map(p=>({...p,id:'pose:'+p.id}))
const drives=loadDrives().filter(d=>!d.app).map(d=>({...d,id:'drive:'+d.id}))
console.log(JSON.stringify([...poses,...drives].filter(p=>!ids.length||ids.some(id=>p.id.endsWith(':'+id)))))
