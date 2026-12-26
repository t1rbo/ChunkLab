const textures=new Map();
let shownPlayers="";
function skinTexture(name){
 if(!textures.has(name)){
  const loading=invoke("skin",{name}).then(async src=>{
   const img=new Image();
   img.src=src;
   await img.decode();
   return img;
  }).catch(()=>null);
  textures.set(name,loading);
 }
 return textures.get(name);
}

async function drawSkin(canvas,user,full=false){
 const key=user.id+":"+user.name;
 canvas.dataset.owner=key;
 const loading=user.id==="legacy"?null:skinTexture(user.name);
 const img=await loading;
 if(canvas.dataset.owner!==key || (loading&&textures.get(user.name)!==loading))return;
 const skin=img||placeholderSkin();
 canvas.title=img?user.name:"Скин недоступен. Обнови его в меню аккаунтов.";
 if(full){
  renderModel(canvas,skin);
  return;
 }
 const context=canvas.getContext("2d");
 context.drawImage(skin,8,8,8,8,0,0,8,8);
 context.drawImage(skin,40,8,8,8,0,0,8,8);
}
function avatar(user){
 const canvas=document.createElement("canvas");
 canvas.width=canvas.height=8;
 drawSkin(canvas,user);
 return canvas;
}
function renderProfiles(){
 const key=JSON.stringify([current.active,current.users]);
 if(key===shownPlayers)return;
 shownPlayers=key;
 const account=$("#account"),player=$("#player");
 const active=current.users.find(user=>user.id===current.active);
 player.hidden=!active;
 if(active){
  const label=document.createElement("span");
  label.textContent=active.name;
  account.replaceChildren(avatar(active),label,"⌄");
  $("#player span").textContent=active.name;
  drawSkin($("#model"),active,true);
 }else account.textContent=current.users.length?"Выбрать аккаунт":"Войти через Ely.by";

 const rows=current.users.map(user=>{
  const selected=user.id===current.active;
  const row=document.createElement("article");
  row.classList.toggle("selected",selected);
  const choose=document.createElement("button");
  choose.className="choose";
  choose.disabled=selected;
  const label=document.createElement("strong");
  const detail=document.createElement("small");
  detail.textContent=(selected?"Выбран":"Выбрать")+(user.remember?"":" · до закрытия");
  label.textContent=user.name;
  label.append(detail);
  choose.append(avatar(user),label);
  choose.onclick=()=>changeAccount(user,false);
  const remove=document.createElement("button");
  remove.className="text";
  remove.textContent="Выйти";
  remove.onclick=()=>changeAccount(user,true);
  row.append(choose,remove);
  return row;
 });
 $("#players").replaceChildren(...rows);
}

async function changeAccount(user,remove){
 if(signing||busy)return;
 signing=true;
 const profiles=$("#profiles");
 $("#notice").textContent=remove?"Завершаем сеанс…":"Проверяем сессию Ely.by…";
 try{
  await invoke(remove?"logout":"restore",{id:user.id});
  const result=remove?"Выполнен выход из "+user.name:"Выбран аккаунт "+user.name;
  message(result);
  $("#notice").textContent=result;
  if(!remove)profiles.close();
 }catch(error){
  $("#notice").textContent=String(error);
  message(error);
 }finally{
  signing=false;
  await refresh();
  if(!current.users.length)profiles.close();
 }
}
function setupProfiles(){
 const profiles=$("#profiles");
 const show=()=>{
  if(signing||busy)return;
  if(!current.users.length)return signIn();
  $("#notice").textContent="Выбери игрока для следующего запуска.";
  profiles.showModal();
 };
 $("#account").onclick=show;
 enableRotation($("#player"),show);
 $("#closeProfiles").onclick=()=>profiles.close();
 $("#addPlayer").onclick=()=>{
  if(signing)return;
  profiles.close();
  signIn();
 };
 $("#reloadSkin").onclick=()=>{
  textures.clear();
  shownPlayers="";
  renderProfiles();
  $("#notice").textContent="Обновляем скины с Ely.by…";
  Promise.all(textures.values()).then(results=>{
   $("#notice").textContent=results.includes(null)?"Часть скинов недоступна.":"Скины обновлены.";
  });
 };
}
