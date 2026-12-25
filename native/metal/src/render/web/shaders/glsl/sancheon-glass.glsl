  float whole=vPart.w,srt=step(59.5,whole),part=whole-20.*srt;
  float hole=1.,rim=.02,eye=0.;
  if(part<40.5){
    float d=vPlace.z+11.35;
    hole=powerGlass(vPlace,d);
    rim=.028;
    eye=step(min(lampEye(vPlace,d),crownLamp(vPlace,d)),.004);
  }else if(part<43.5){
    float style=part-41.;
    hole=srt>.5?bayPane(vPlace,style):bandPane(vPlace,style);
    // 산천은 창 사이도 같은 검은 유리로 이어진다.
    if(srt<.5)hole=max(hole,-1.);
  }else{
    hole=doorGlass(vPlace,0.);
    rim=.030;
  }
  if(hole>.004)discard;
  float edge=1.-smoothstep(rim-.004,rim+.004,-hole);
  if(part>40.5&&part<43.5&&srt<.5){
    float pane=bayPane(vPlace,part-41.);
    edge=max(edge,smoothstep(-.004,.004,pane+.012));
  }
  diffuseColor.rgb=vec3(.006,.007,.008);
  float density=mix(mix(.56,.34,step(part,40.5)),.12,eye);
