function placeholderSkin(){
 const skin=document.createElement("canvas");
 skin.width=64;
 skin.height=32;
 const paint=skin.getContext("2d");
 paint.fillStyle="#325468";
 paint.fillRect(0,0,32,16);
 paint.fillStyle="#86f3c8";
 paint.fillRect(10,11,1,2);
 paint.fillRect(13,11,1,2);
 paint.fillStyle="#387f80";
 paint.fillRect(16,16,40,16);
 paint.fillStyle="#283652";
 paint.fillRect(0,16,16,16);
 return skin;
}

function renderModel(model,skin){
 const modern=skin.height===64;
 const probe=document.createElement("canvas").getContext("2d");
 probe.drawImage(skin,0,0);
 const slim=modern&&probe.getImageData(54,20,1,1).data[3]===0;
 const arm=slim?3:4;
 const faces=document.createDocumentFragment();

 // One model unit corresponds to a single texel in the 64-pixel skin atlas.
 function box(x,y,width,height,depth,u,v,inflate=0,mirror=false){
  function face(s,t,w,h,dx,dy,dz,rotation,light){
   const surface=document.createElement("canvas");
   surface.width=w;
   surface.height=h;
   const paint=surface.getContext("2d");
   if(mirror){
    paint.translate(w,0);
    paint.scale(-1,1);
   }
   paint.drawImage(skin,u+s,v+t,w,h,0,0,w,h);
   const style=surface.style;
   style.width=(w+2*inflate)+"em";
   style.height=(h+2*inflate)+"em";
   style.left=(x+dx-w/2-inflate)+"em";
   style.top=(y+dy-h/2-inflate)+"em";
   style.transform="translateZ("+dz+"em) "+rotation;
   style.filter="brightness("+light+")";
   faces.append(surface);
  }
  const side=width/2+inflate;
  const end=height/2+inflate;
  const front=depth/2+inflate;
  face(depth,depth,width,height,0,0,front,"",1);
  face(2*depth+width,depth,width,height,0,0,-front,"rotateY(180deg)",.92);
  face(mirror?depth+width:0,depth,depth,height,-side,0,0,"rotateY(-90deg)",.86);
  face(mirror?0:depth+width,depth,depth,height,side,0,0,"rotateY(90deg)",.76);
  face(depth,0,width,depth,0,-end,0,"rotateX(90deg)",1.12);
  face(depth+width,0,width,depth,0,end,0,"rotateX(-90deg)",.65);
 }
 box(0,-12,8,8,8,0,0);
 box(0,-12,8,8,8,32,0,.5);
 box(0,-2,8,12,4,16,16);
 box(-4-arm/2,-2,arm,12,4,40,16);
 box(-2,10,4,12,4,0,16);
 if(modern){
  box(4+arm/2,-2,arm,12,4,32,48);
  box(2,10,4,12,4,16,48);
  box(0,-2,8,12,4,16,32,.25);
  box(-4-arm/2,-2,arm,12,4,40,32,.25);
  box(4+arm/2,-2,arm,12,4,48,48,.25);
  box(-2,10,4,12,4,0,32,.25);
  box(2,10,4,12,4,0,48,.25);
 }else{
  box(4+arm/2,-2,arm,12,4,40,16,0,true);
  box(2,10,4,12,4,0,16,0,true);
 }
 model.replaceChildren(faces);
}

function enableRotation(player,openProfiles){
 const model=player.querySelector("#model");
 let yaw=-28,tilt=-10,drag=null,moved=false;
 function rotate(horizontal,vertical){
  yaw=horizontal%360;
  tilt=Math.max(-60,Math.min(60,vertical));
  model.style.setProperty("--yaw",yaw+"deg");
  model.style.setProperty("--tilt",tilt+"deg");
 }
 player.onpointerdown=event=>{
  if(event.button!==0||drag)return;
  moved=false;
  drag={id:event.pointerId,x:event.clientX,y:event.clientY,yaw,tilt};
  player.setPointerCapture(event.pointerId);
 };
 player.onpointermove=event=>{
  if(!drag||drag.id!==event.pointerId)return;
  const dx=event.clientX-drag.x,dy=event.clientY-drag.y;
  if(!moved&&Math.hypot(dx,dy)<4)return;
  moved=true;
  player.classList.add("dragging");
  rotate(drag.yaw+dx,drag.tilt-dy*.55);
 };
 player.onlostpointercapture=event=>{
  if(drag?.id===event.pointerId){
   drag=null;
   player.classList.remove("dragging");
  }
 };
 player.onclick=event=>{
  if(!moved||event.detail===0)openProfiles();
 };
 player.onkeydown=event=>{
  switch(event.key){
   case "ArrowLeft":rotate(yaw-15,tilt);break;
   case "ArrowRight":rotate(yaw+15,tilt);break;
   case "ArrowUp":rotate(yaw,tilt+10);break;
   case "ArrowDown":rotate(yaw,tilt-10);break;
   case "Home":rotate(-28,-10);break;
   default:return;
  }
  event.preventDefault();
 };
}
