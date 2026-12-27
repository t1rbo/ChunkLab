const $=selector=>document.querySelector(selector);
const invoke=window.__TAURI__.core.invoke;
let current={},busy=false,signing=false;
const message=text=>$("#message").textContent=text;
function page(name){
 document.querySelectorAll("section").forEach(el=>el.hidden=el.id!==name);
 document.querySelectorAll("nav button").forEach(el=>el.classList.toggle("active",el.dataset.page===name));
}
document.querySelectorAll("[data-page]").forEach(el=>el.onclick=()=>page(el.dataset.page));
document.querySelectorAll("[data-open]").forEach(el=>el.onclick=()=>invoke("open",{place:el.dataset.open,edition:edition.value}).catch(message));
const edition=$("#edition");
edition.value=localStorage.edition||"chunklab";
if(!edition.value)edition.value="chunklab";
function showEdition(){
 const core=edition.value==="chunklab",vanilla=edition.value==="vanilla";
 $("#editionTitle").textContent=vanilla?"Без Forge":"Forge 14.23.5.2860";
 $("#forgeCard").hidden=vanilla;
 $("#coreCard").hidden=$("#export").hidden=$("#options").hidden=!core;
 $("#folder").dataset.open=vanilla?"root":"mods";
 $("#folder").textContent=vanilla?"Папка игры ↗":"Папка модов ↗";
 $("#metrics h2").textContent="Пересборка секций · Forge + ChunkLab";
}
showEdition();
edition.onchange=async()=>{
 $("#applyGraphics").checked=false;
 localStorage.edition=edition.value;
 showEdition();
 $("#play").disabled=true;
 await refresh();
 message(current.ready?"Сборка установлена":"При установке будет создана отдельная папка игры.");
};
for(const key of ["lazy","frustum"]){
 const flag=$("#"+key);
 flag.checked=localStorage[key]!=="false";
 flag.onchange=()=>localStorage[key]=String(flag.checked);
}
let fps=[60,120,144].includes(Number(localStorage.targetFps))?Number(localStorage.targetFps):0;
function renderFps(){
 document.querySelectorAll("[data-fps]").forEach(button=>{
  const value=Number(button.dataset.fps);
  button.setAttribute("aria-pressed",String(fps===value));
  button.onclick=()=>{fps=value;localStorage.targetFps=String(value);renderFps()};
 });
 $("#options").textContent=fps?"Оптимизация · "+fps+" FPS":"Оптимизация";
}
renderFps();
$("#options").onclick=()=>$("#optimizations").showModal();
$("#closeOptions").onclick=$("#doneOptions").onclick=()=>$("#optimizations").close();
const rust=$("#rust"),ram=$("#ram");
rust.checked=localStorage.engine!=="java";
ram.value=localStorage.ram||4;
const auto=$("#auto"), applyGraphics=$("#applyGraphics");
auto.checked=localStorage.autoTune===undefined ? localStorage.ram===undefined : localStorage.autoTune==="true";
let pc;
const gb=mb=>(mb/1024).toLocaleString("ru",{maximumFractionDigits:1})+" ГБ";
async function diagnose(){
 $("#scan").disabled=true;
 try{
  pc=await invoke("diagnose");
  $("#cpu").textContent=pc.cpu;
  $("#threads").textContent="Логических процессоров · "+pc.threads;
  $("#gpu").textContent=pc.gpu.join(" · ")||"Не определена";
  $("#physical").textContent=pc.total?gb(pc.free)+" из "+gb(pc.total)+" свободно":"Нет данных об ОЗУ";
  $("#space").textContent=pc.disk===null?"Диск не определён":"На диске свободно "+gb(pc.disk);
  $("#javaStatus").textContent=pc.java||"Установится автоматически";
  $("#javaHint").textContent=pc.java?"Готова к запуску":"Temurin · загрузка 38 МБ";
  const p=pc.plan;
  $("#tier").textContent=p.name;
  $("#recommendation").textContent=p.ram+" ГБ · Дальность "+p.distance+" чанков · Графика: "+(p.fancy?"детальная":"быстрая")+" · Частицы: "+["все","меньше","минимум"][p.particles];
  settings();
 }catch(e){$("#recommendation").textContent="Диагностика недоступна. "+String(e)}
 finally{$("#scan").disabled=false}
}
$("#scan").onclick=diagnose;
auto.onchange=()=>{localStorage.autoTune=String(auto.checked);settings()};
applyGraphics.onchange=settings;
localStorage.removeItem("client");
function settings(){
 localStorage.engine=rust.checked?"rust":"java";
 if(!auto.checked)ram.value=localStorage.ram||4;
 $("#mode").textContent=rust.checked?"Rust · при запуске":"Java · при запуске";
 ram.disabled=auto.checked||busy;
 const limit=auto.checked?pc?.plan.ram:Number(ram.value);
 $("#memory").textContent=limit?limit+" ГБ":"…";
 if(auto.checked&&limit)ram.value=limit;
 const alerts=[];
 if(pc?.disk!=null&&pc.disk<2048)alerts.push("На диске меньше 2 ГБ. Освободи место перед установкой.");
 if(pc?.total&&pc.free<(auto.checked?limit:Number(ram.value))*1024+512)alerts.push("Мало свободной памяти. Закрой лишние программы или уменьши лимит.");
 if(applyGraphics.checked)alerts.push("Предыдущие параметры сохранятся в options.txt.chunklab-backup.");
 $("#warning").textContent=alerts.join(" ");
}
rust.oninput=settings;
ram.oninput=()=>{localStorage.ram=ram.value;settings()};
settings();
function sample(mode,data){
 const row=document.createElement("article");
 const title=document.createElement("strong");
 title.textContent=mode;
 const value=document.createElement("span");
 value.textContent=data.time?new Date(+data.time).toLocaleString("ru")+"   ·   "+data.sections+" секций   ·   P95 "+data.p95+" мс":"Пока нет замеров";
 row.append(title,value);
 return row;
}
async function refresh(){
 const selected=edition.value;
 const snapshot=await invoke("state",{edition:selected});
 if(selected!==edition.value)return;
 current=snapshot;
 $("#path").textContent=current.path;
 renderProfiles();
 $("#account").disabled=signing||busy;
 $("#play").disabled=busy||signing;
 $("#repair").disabled=busy;
 $("#repair").hidden=!current.ready;
 $("#official").disabled=$("#options").disabled=busy;
 $("#play").textContent=busy?"Выполняется…":!current.ready?"↓  Установить":current.name?"▶  Играть":"Войти и играть";
 $("#startup").textContent=current.startup.engine?"Последний запуск · "+current.startup.engine:"Запусти игру для сбора статистики";
 $("#samples").replaceChildren(sample("Java",current.java),sample("Rust",current.rust));
 const live=current.adaptive;
 const fresh=live?.time && +live.time>=+current.startup.time && Date.now()-Number(live.time)<5500;
 $("#fpsReport").hidden=!fresh;
 if(fresh){
  const quality=["Исходное качество","Меньше частиц и простые облака","Минимум частиц, без облаков и теней","Дальность −2 чанка, минимум 4","Дальность −4 чанка, минимум 4"];
  const limit=live.target===live.effective?"":" · Лимит "+live.effective;
  $("#fpsReport").textContent=live.fps+" FPS · Цель "+live.target+limit+" · "+quality[live.level];
 }
 if(busy && current.progress[0]){
 message(current.progress[0]);
 $("progress").value=current.progress[1];
 }
}

const form=$("#auth"),dialog=$("dialog");
function securitySettings(){
 const secure=$("#secure").checked;
 $("#remember").disabled=secure;
 $("#remember").checked=!secure;
 $("#secureHint").hidden=!secure;
}
$("#secure").onchange=securitySettings;
let pending=false;
dialog.oncancel=event=>{if(pending)event.preventDefault()};
$("#cancel").onclick=()=>dialog.close();
function setPending(value){
 pending=value;
 $("#submit").disabled=value;
 $("#cancel").disabled=value;
 $("#submit").textContent=value?"Входим…":"Войти";
}
form.onsubmit=async event=>{
 event.preventDefault();
 if(pending)return;
 setPending(true);
 $("#feedback").textContent="Подключение к Ely.by…";
 try{
  await invoke("login",{username:$("#username").value,password:$("#password").value,otp:$("#otp").value,remember:$("#remember").checked,require2fa:$("#secure").checked});
  dialog.close("success");
 }catch(error){
  if(error==="OTP_REQUIRED"){
   $("#factor").hidden=false;
   $("#otp").required=true;
   $("#feedback").textContent="Введите шестизначный код подтверждения.";
  }else{
   $("#feedback").textContent=String(error);
  }
  if(!$("#factor").hidden){
   $("#otp").value="";
   $("#otp").focus();
  }
 }finally{setPending(false)}
};
async function signIn(){
 if(signing||busy)return false;
 signing=true;
 try{
  dialog.returnValue="";
  $("#feedback").textContent="Данные отправляются в Ely.by. Лаунчер не сохраняет пароль.";
  const closed=new Promise(resolve=>dialog.addEventListener("close",resolve,{once:true}));
  dialog.showModal();
  await closed;
  if(dialog.returnValue==="success"){
   message("Вход через Ely.by выполнен");
   return true;
  }
  return false;
 }catch(error){message(error);return false}
 finally{
  form.reset();
  securitySettings();
  $("#factor").hidden=true;
  $("#otp").required=false;
  signing=false;
  await refresh();
 }
}
setupProfiles();
async function run(play,official=false){
 if(busy||signing)return;
 if(play&&!current.name&&current.users?.length){$("#account").click();return}
 if(play&&!current.name&&!await signIn())return;
 busy=true;
 const overwrite=!official&&applyGraphics.checked;
 if(!official)applyGraphics.checked=false;
 auto.disabled=ram.disabled=applyGraphics.disabled=true;
 $("#play").disabled=true;
 $("#repair").disabled=true;
 edition.disabled=rust.disabled=true;
 message("Проверка файлов…");
 $("progress").hidden=false;
 $("progress").value=0;
 try{
 await invoke(official?"official":"run",{play,fps:official||edition.value==="chunklab"?fps:0,auto:auto.checked,applyGraphics:overwrite,ram:Number(ram.value)*1024,rust:rust.checked,edition:edition.value,frustum:$("#frustum").checked,lazy:$("#lazy").checked});
 message(official?"Выбери профиль ChunkLab в официальном Minecraft Launcher":play?"Игра закрыта":"Сборка установлена и проверена");
 }catch(e){message(e)}
 finally{busy=false;auto.disabled=applyGraphics.disabled=edition.disabled=rust.disabled=false;settings();$("progress").hidden=true;await refresh();await diagnose()}
}
$("#play").onclick=()=>run(current.ready);
$("#repair").onclick=()=>run(false);
$("#official").onclick=()=>run(false,true);
async function start(){
 signing=true;
 $("#account").disabled=true;
 $("#account").textContent="Проверка входа…";
 message("Восстанавливаем сессию Ely.by…");
 try{
  const restored=await invoke("restore",{id:null});
  signing=false;
  await refresh();
  message(restored?"Вход через Ely.by восстановлен":current.ready?"Сборка установлена":"Выбери сборку для установки. Миры и моды каждой сборки хранятся отдельно.");
 }catch(error){
  signing=false;
  await refresh();
  message(error);
 }
 setInterval(()=>refresh().catch(message),1000);
}
start().catch(message);
diagnose();
