const {app,BrowserWindow,Menu,shell,dialog}=require('electron');
const {autoUpdater}=require('electron-updater');
const path=require('path');
if(!app.requestSingleInstanceLock())app.quit();
let win;
/* Update messages follow the language chosen inside the app. */
const TEXT={
 tr:{found:v=>`Globa'nın yeni sürümü var (${v}). İndirilsin mi?`,yes:'İndir',no:'Sonra',ready:'Güncelleme indirildi. Şimdi kurulsun mu?',install:'Kur ve yeniden başlat',fail:'Güncelleme indirilemedi. Daha sonra tekrar denenecek.'},
 en:{found:v=>`A new version of Globa is available (${v}). Download it?`,yes:'Download',no:'Later',ready:'The update is downloaded. Install it now?',install:'Install and restart',fail:"The update couldn't be downloaded. It will be tried again later."},
 es:{found:v=>`Hay una versión nueva de Globa (${v}). ¿Descargarla?`,yes:'Descargar',no:'Más tarde',ready:'Actualización descargada. ¿Instalarla ahora?',install:'Instalar y reiniciar',fail:'No se pudo descargar la actualización. Se intentará más tarde.'}};
async function text(){try{const ui=await win.webContents.executeJavaScript("JSON.parse(localStorage.getItem('lingo')||'{}').ui");return TEXT[ui]||TEXT.tr}catch(e){return TEXT.tr}}
const ask=async(message,yes,no)=>(await dialog.showMessageBox(win,{type:'question',title:'Globa',message,buttons:[yes,no],defaultId:0,cancelId:1})).response===0;
function updates(){
 autoUpdater.autoDownload=false;autoUpdater.autoInstallOnAppQuit=false;
 let downloading=false;
 autoUpdater.on('update-available',async i=>{const t=await text();if(await ask(t.found(i.version),t.yes,t.no)){downloading=true;autoUpdater.downloadUpdate().catch(()=>{})}});
 autoUpdater.on('update-downloaded',async()=>{const t=await text();if(await ask(t.ready,t.install,t.no))autoUpdater.quitAndInstall()});
 /* A failed check (offline, or the releases are not public) is silent; a failed download the user asked for is not. */
 autoUpdater.on('error',async()=>{if(downloading){downloading=false;const t=await text();dialog.showMessageBox(win,{title:'Globa',message:t.fail})}});
 autoUpdater.checkForUpdates().catch(()=>{});
}
function open(){
 win=new BrowserWindow({width:460,height:860,minWidth:360,minHeight:600,backgroundColor:'#171a3d',title:'Globa',
  icon:path.join(__dirname,'icon.png'),webPreferences:{contextIsolation:true,sandbox:true,nodeIntegration:false}});
 win.webContents.setWindowOpenHandler(({url})=>{if(url.startsWith('https:'))shell.openExternal(url);return{action:'deny'}});
 win.webContents.on('will-navigate',e=>e.preventDefault());
 win.loadFile(path.join(__dirname,'index.html'));
 win.webContents.once('did-finish-load',()=>{if(app.isPackaged)updates()});
}
app.on('second-instance',()=>{if(win){if(win.isMinimized())win.restore();win.focus()}});
app.whenReady().then(()=>{Menu.setApplicationMenu(null);app.setAppUserModelId('com.globa.app');open()});
app.on('window-all-closed',()=>app.quit());
