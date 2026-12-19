// Export the GLSL the web build compiles: three.js's library and chunks, the
// environment filters and the film passes. The Metal build translates these
// strings instead of keeping a hand-written copy that could drift.
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import * as T from 'three'
import {DataUtils} from 'three'
import {getDFGLUT} from '../../../node_modules/three/src/renderers/shaders/DFGLUTData.js'
import {Film} from '../../../src/scene/post.ts'
import {WeatherEffects} from '../../../src/scene/weather.ts'

const out=process.argv[2]
const pair=m=>({vertex:m.vertexShader,fragment:m.fragmentShader,defines:m.defines??{}})
const library={}
for(const [type,id] of Object.entries({MeshBasicMaterial:'basic',MeshLambertMaterial:'lambert',MeshStandardMaterial:'physical',
  MeshPhysicalMaterial:'physical',MeshPhongMaterial:'phong',MeshDepthMaterial:'depth',LineBasicMaterial:'basic',PointsMaterial:'points',
  SpriteMaterial:'sprite',BackgroundCubeMaterial:'backgroundCube',BackgroundMaterial:'background'}))library[type]=pair(T.ShaderLib[id])

// The filters are built lazily. Let the generator construct them without drawing.
const filter=new T.PMREMGenerator({})
filter._renderCube=()=>{}
filter._cubeSize=256
filter._getSourceTarget=()=>filter._sourceTarget
filter._sourceTarget={texture:null}
filter._applyPMREM({texture:{mipmaps:[0,1,2,3,4,5]}})
filter._textureToCubemap({mapping:T.EquirectangularReflectionMapping})
filter._textureToCubemap({mapping:T.CubeReflectionMapping})
const pmrem={ggx:pair(filter._ggxMaterial),integrate:pair(filter._integrationMaterial),
  equirect:pair(filter._equirectMaterial),cubemap:pair(filter._cubemapMaterial)}

// A sharp sky is drawn from a cube made by the render target itself.
let panorama
new T.WebGLCubeRenderTarget(4).fromEquirectangularTexture({coordinateSystem:T.WebGLCoordinateSystem,xr:{},getRenderTarget(){},setRenderTarget(){},
  getActiveCubeFace(){},getActiveMipmapLevel(){},render(mesh){panorama??=pair(mesh.material)}},new T.Texture())

const film=new Film({extensions:{has:()=>true},capabilities:{maxSamples:4}})
const passes={}
for(const [name,key] of Object.entries({occlusion:'contact',composite:'result',bright:'glow',blur:'gauss',dissolve:'dissolve'}))passes[name]=pair(film[key])

// Clouds, rain and drops have shaders of their own. Wet ground is a patch on
// whatever shader the ground already has: the head goes in front of the
// fragment shader, the body takes the place of one include. `WEIGHT` marks
// where the share of cover is written.
const sky=new WeatherEffects(new T.Scene())
const weather={'weather-clouds':pair(sky.sky.material),'weather-field':pair(sky.field.material),'weather-beads':pair(sky.beads.material)}
const ground=new T.MeshStandardMaterial(),spot='#include <normal_fragment_maps>'
sky.surface(ground,.123)
const wet={uniforms:{},vertexShader:'',fragmentShader:'\0'+spot+'\0'}
ground.onBeforeCompile(wet)
const [head,body]=wet.fragmentShader.split('\0')
if(!body?.includes('0.123')||body.split(spot).length!==2)throw Error('The weather patch of weather.ts has changed')
const cover={head,spot,body:body.replace('0.123','WEIGHT')}

const lut=getDFGLUT().image
writeFileSync(join(out,'web-shaders.json'),JSON.stringify({revision:T.REVISION,chunks:T.ShaderChunk,library,pmrem,sky:panorama,film:passes,weather,cover,
  dfg:{size:lut.width,data:[...lut.data].map(v=>DataUtils.fromHalfFloat(v))}}))
