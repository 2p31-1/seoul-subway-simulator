// Export the GLSL the web build compiles: three.js's library and chunks, the
// environment filters and the film passes. The Metal build translates these
// strings instead of keeping a hand-written copy that could drift.
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import * as T from 'three'
import {DataUtils} from 'three'
import {getDFGLUT} from '../../../node_modules/three/src/renderers/shaders/DFGLUTData.js'
import {Film} from '../../../src/scene/post.ts'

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
let sky
new T.WebGLCubeRenderTarget(4).fromEquirectangularTexture({coordinateSystem:T.WebGLCoordinateSystem,xr:{},getRenderTarget(){},setRenderTarget(){},
  getActiveCubeFace(){},getActiveMipmapLevel(){},render(mesh){sky??=pair(mesh.material)}},new T.Texture())

const film=new Film({extensions:{has:()=>true},capabilities:{maxSamples:4}})
const passes={}
for(const [name,key] of Object.entries({occlusion:'contact',composite:'result',bright:'glow',blur:'gauss',dissolve:'dissolve'}))passes[name]=pair(film[key])

const lut=getDFGLUT().image
writeFileSync(join(out,'web-shaders.json'),JSON.stringify({revision:T.REVISION,chunks:T.ShaderChunk,library,pmrem,sky,film:passes,
  dfg:{size:lut.width,data:[...lut.data].map(v=>DataUtils.fromHalfFloat(v))}}))
