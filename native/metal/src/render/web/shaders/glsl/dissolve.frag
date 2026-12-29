
      uniform samplerCube baseEnv,platformEnv;
      uniform float weight,lod,span;
      uniform vec2 yaw;
      varying vec3 vWorldDirection;
      void main(){
        vec3 ray=vWorldDirection;
        vec3 world=vec3(yaw.x*ray.x-yaw.y*ray.z,ray.y,yaw.y*ray.x+yaw.x*ray.z);
        gl_FragColor=mix(textureLod(baseEnv,world,lod),textureLod(platformEnv,ray,lod*span),weight);
      }