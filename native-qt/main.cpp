// Native Qt shell. No HTTP server, no IPC exposed to the remote Skin Browser, no second GUI toolkit.
#include <QApplication>
#include <QBuffer>
#include <QClipboard>
#include <QCloseEvent>
#include <QDir>
#include <QDragEnterEvent>
#include <QDropEvent>
#include <QFile>
#include <QFileDialog>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMessageBox>
#include <QMimeData>
#include <QMimeDatabase>
#include <QProcess>
#include <QProcessEnvironment>
#include <QScreen>
#include <QTimer>
#include <QUrlQuery>
#include <QWebChannel>
#include <QWebEngineCookieStore>
#include <QWebEngineDownloadRequest>
#include <QWebEnginePage>
#include <QWebEngineProfile>
#include <QWebEngineScript>
#include <QWebEngineScriptCollection>
#include <QWebEngineSettings>
#include <QWebEngineUrlRequestJob>
#include <QWebEngineUrlScheme>
#include <QWebEngineUrlSchemeHandler>
#include <QWebEngineView>
#include <QWindow>
#include <QNetworkCookie>
#include <functional>
#include <algorithm>
#include <unistd.h>
#include <malloc.h>

static QString textFile(const QString &path) {QFile f(path);return f.open(QIODevice::ReadOnly)?QString::fromUtf8(f.readAll()):QString();}
static QByteArray json(const QJsonValue &v) {
    // Qt's document supports objects/arrays only; strip a one-element wrapper for scalar values.
    auto out=QJsonDocument(QJsonArray{v}).toJson(QJsonDocument::Compact);return out.mid(1,out.size()-2);
}
static QString js(const QJsonValue &v) {return QString::fromUtf8(json(v));}
static bool trusted(const QUrl &u) {
    const auto h=u.host().toLower();return u.scheme()=="https" && (h=="warthunder.com"||h.endsWith(".warthunder.com")||h=="gaijin.net"||h.endsWith(".gaijin.net"));
}
static void addScript(QWebEnginePage *page,const QString &name,const QString &source) {
    QWebEngineScript s;s.setName(name);s.setSourceCode(source);s.setInjectionPoint(QWebEngineScript::DocumentCreation);
    s.setWorldId(QWebEngineScript::MainWorld);s.setRunsOnSubFrames(false);page->scripts().insert(s);
}

class Files final : public QWebEngineUrlSchemeHandler {
    QString frontend;
public:
    explicit Files(QString root,QObject *p):QWebEngineUrlSchemeHandler(p),frontend(QDir(root).canonicalPath()){}
    void requestStarted(QWebEngineUrlRequestJob *job) override {
        if(job->requestMethod()!="GET"&&job->requestMethod()!="HEAD"){job->fail(QWebEngineUrlRequestJob::RequestDenied);return;}
        const auto u=job->requestUrl();QString path;
        if(u.scheme()=="td3app") {
            if(u.host()!="localhost"){job->fail(QWebEngineUrlRequestJob::RequestDenied);return;}
            path=QFileInfo(frontend+u.path()).canonicalFilePath();
            if(path.isEmpty()||!path.startsWith(frontend+"/")){job->fail(QWebEngineUrlRequestJob::RequestDenied);return;}
        } else {
            // Images/video only, matching GTK's td3file protocol. Stream from QFile; never read a video into RAM.
            path=QUrl::fromPercentEncoding(u.path(QUrl::FullyEncoded).mid(1).toUtf8());
            const auto ext=QFileInfo(path).suffix().toLower();
            if(!QDir::isAbsolutePath(path)||!QStringList{"png","jpg","jpeg","webp","svg","gif","ico","mp4","webm","ivf"}.contains(ext)){
                job->fail(QWebEngineUrlRequestJob::RequestDenied);return;
            }
            if(job->initiator().scheme()!="td3app"){job->fail(QWebEngineUrlRequestJob::RequestDenied);return;}
        }
        auto f=new QFile(path,job);
        if(!f->open(QIODevice::ReadOnly)){job->fail(QWebEngineUrlRequestJob::UrlNotFound);return;}
        auto mime=QMimeDatabase().mimeTypeForFile(path).name().toUtf8();
        if(path.endsWith(".js"))mime="application/javascript";
        job->reply(mime,f);
    }
};

class Shell;
class Page final : public QWebEnginePage {
public:
    std::function<bool(const QUrl&,bool)> navigate;
    Page(QWebEngineProfile *p,QObject *parent):QWebEnginePage(p,parent){}
    bool acceptNavigationRequest(const QUrl &u,NavigationType,bool main) override {return navigate? navigate(u,main):false;}
    void javaScriptConsoleMessage(JavaScriptConsoleMessageLevel level,const QString &message,int line,const QString &source) override {
        if(qEnvironmentVariableIsSet("TD3_DEBUG")||level==ErrorMessageLevel)
            qWarning().noquote()<<source<<line<<message;
    }
};
class View final : public QWebEngineView {
public:
    std::function<void(QStringList)> dropped;
    std::function<void(QString)> drag;
    std::function<void()> closed;
    void closeEvent(QCloseEvent *e) override {if(closed)closed();QWebEngineView::closeEvent(e);}
    using QWebEngineView::QWebEngineView;
    void dragEnterEvent(QDragEnterEvent *e) override {
        if(e->mimeData()->hasUrls()&&dropped){e->acceptProposedAction();if(drag)drag("tauri://drag-enter");}else QWebEngineView::dragEnterEvent(e);
    }
    void dragLeaveEvent(QDragLeaveEvent *e) override {if(drag)drag("tauri://drag-leave");QWebEngineView::dragLeaveEvent(e);}
    void dragMoveEvent(QDragMoveEvent *e) override {if(e->mimeData()->hasUrls()&&dropped)e->acceptProposedAction();else QWebEngineView::dragMoveEvent(e);}
    void dropEvent(QDropEvent *e) override {
        if(e->mimeData()->hasUrls()&&dropped){QStringList paths;for(const auto &u:e->mimeData()->urls())if(u.isLocalFile())paths<<u.toLocalFile();dropped(paths);e->acceptProposedAction();}else QWebEngineView::dropEvent(e);
    }
    bool event(QEvent *e) override {
        if(e->type()==QEvent::WindowStateChange) {
            auto state=isMinimized()?QWebEnginePage::LifecycleState::Frozen:QWebEnginePage::LifecycleState::Active;
            QTimer::singleShot(0,page(),[p=page(),state]{p->setLifecycleState(state);});
        }
        return QWebEngineView::event(e);
    }
};
class Bridge final : public QObject {
    Q_OBJECT
    Shell *shell;
public:
    Bridge(Shell *s,QObject *parent):QObject(parent),shell(s){}
    Q_INVOKABLE void invoke(QString id,QString cmd,QString args);
Q_SIGNALS:
    void result(QString json);
    void appEvent(QString name,QString payload);
};

class Shell final : public QObject {
    Q_OBJECT
public:
    QString home, data, assets, launcher, skinWt, frameStyle;
    QProcess host;
    QByteArray incoming;
    QHash<QString,std::function<void(QJsonObject)>> callbacks;
    QHash<QString,QNetworkCookie> cookies;
    View *main=nullptr,*skin=nullptr;
    Page *mainPage=nullptr,*skinPage=nullptr;
    Bridge *bridge=nullptr;
    QWebEngineProfile *profile=nullptr,*skinProfile=nullptr;
    QTimer gameTimer, trimTimer;
    quint64 serial=0, job=0, skinSession=0;
    bool wasPlaying=false, checking=false, closing=false, nativeFrame=false;
    QSet<QString> downloads, pendingIds;
    Shell(QString h,QString d,QString a,QString l,QString frame):home(h),data(d),assets(a),launcher(l),frameStyle(frame){}
    ~Shell() override {
        closing=true;
        gameTimer.stop();
        // Pages must die before their profiles. Closing the private pipe stops the Rust worker as well.
        if(skin){delete skin;skin=nullptr;skinPage=nullptr;}
        if(main){delete main;main=nullptr;mainPage=nullptr;}
        delete skinProfile;skinProfile=nullptr;
        delete profile;profile=nullptr;
        host.closeWriteChannel();
        if(!host.waitForFinished(1500)){host.terminate();if(!host.waitForFinished(500))host.kill();}
    }
    void reply(QString id,QJsonValue value=QJsonValue()) {emit bridge->result(QString::fromUtf8(QJsonDocument(QJsonObject{{"id",id},{"ok",value}}).toJson(QJsonDocument::Compact)));}
    void fail(QString id,QString reason) {emit bridge->result(QString::fromUtf8(QJsonDocument(QJsonObject{{"id",id},{"error",reason}}).toJson(QJsonDocument::Compact)));}
    void emitEvent(QString name,QJsonValue payload) {emit bridge->appEvent(name,QString::fromUtf8(json(payload)));}
    void request(QString cmd,QJsonObject args,std::function<void(QJsonObject)> done) {
        auto id="native-"+QString::number(++serial);callbacks[id]=std::move(done);write(id,cmd,args);
    }
    void write(QString id,QString cmd,QJsonObject args) {
        if(host.state()!=QProcess::Running){
            QJsonObject r{{"id",id},{"error","The Rust backend is not running. Restart the app."}};
            if(callbacks.contains(id))callbacks.take(id)(r);else fail(id,r["error"].toString());return;
        }
        // Bounded outgoing bytes: fail visibly instead of queuing unlimited multi-megabyte edits.
        if(host.bytesToWrite()>32*1024*1024){fail(id,"The backend is busy. Try again when the current operation finishes.");return;}
        if(!callbacks.contains(id))pendingIds.insert(id);
        host.write(QJsonDocument(QJsonObject{{"id",id},{"cmd",cmd},{"args",args}}).toJson(QJsonDocument::Compact)+'\n');
    }
    bool start() {
        bridge=new Bridge(this,this);
        trimTimer.setSingleShot(true);trimTimer.setInterval(500);
        connect(&trimTimer,&QTimer::timeout,this,[]{malloc_trim(0);});
        connect(&host,&QProcess::readyReadStandardOutput,this,[this]{
            incoming+=host.readAllStandardOutput();
            qsizetype at;
            while((at=incoming.indexOf('\n'))>=0){
                auto line=incoming.left(at);incoming.remove(0,at+1);
                if(line.size()>1024*1024)trimTimer.start();
                // Database text is already JSON-encoded by Rust. Forward ordinary JS replies verbatim,
                // rather than decoding/re-encoding multi-megabyte strings in C++ a second time.
                if(line.startsWith("{\"id\":\"")){
                    auto end=line.indexOf('"',7);auto id=line.mid(7,end-7);
                    if(!id.isEmpty()&&std::all_of(id.begin(),id.end(),[](char c){return c>='0'&&c<='9';})){
                        pendingIds.remove(QString::fromLatin1(id));
                        emit bridge->result(QString::fromUtf8(line));continue;
                    }
                }
                auto r=QJsonDocument::fromJson(line).object();
                if(r.contains("event")){
                    auto name=r["event"].toString();auto payload=r["payload"];
                    if(name=="__skin_js") {auto p=payload.toObject();if(skinPage&&p["session"].toInteger()==qint64(skinSession))skinPage->runJavaScript(p["js"].toString());}
                    else emitEvent(name,payload);
                }else if(callbacks.contains(r["id"].toString()))callbacks.take(r["id"].toString())(r);
                else {pendingIds.remove(r["id"].toString());emit bridge->result(QString::fromUtf8(QJsonDocument(r).toJson(QJsonDocument::Compact)));}
            }
            if(incoming.isEmpty()&&incoming.capacity()>1024*1024)incoming.squeeze();
        });
        connect(&host,&QProcess::readyReadStandardError,this,[this]{auto b=host.readAllStandardError();fwrite(b.constData(),1,b.size(),stderr);});
        connect(&host,qOverload<int,QProcess::ExitStatus>(&QProcess::finished),this,[this](int,QProcess::ExitStatus){
            if(!closing){
                for(const auto &id:pendingIds){fail(id,"The Rust backend exited. Restart the app.");}
                pendingIds.clear();
                emitEvent("td3-backend-error","The Rust backend exited. Restart the app.");mainPage->runJavaScript("alert('The Rust backend exited. Restart the app. Your saved data is safe.');");}
        });
        host.start(home+"/td3-host",{home,data});
        if(!host.waitForStarted(5000)){QMessageBox::critical(nullptr,"Empester",host.errorString());return false;}
        main=new View;main->setWindowTitle("Empester Test Drive 1.0 Linux");main->setWindowFlags(Qt::Window | (nativeFrame ? Qt::WindowFlags() : Qt::WindowFlags(Qt::FramelessWindowHint)));
        main->resize(1366,860);main->setMinimumSize(1100,680);
        main->closed=[this]{closeSkin();QTimer::singleShot(0,qApp,&QApplication::quit);};
        // Local UI has no HTTP resources: keep it off the record with no browser disk cache.
        profile=new QWebEngineProfile(this);profile->setHttpCacheType(QWebEngineProfile::NoCache);
        auto files=new Files(assets,profile);profile->installUrlSchemeHandler("td3app",files);profile->installUrlSchemeHandler("td3file",files);
        mainPage=new Page(profile,main);main->setPage(mainPage);
        mainPage->navigate=[](const QUrl &u,bool){return u.scheme()=="td3app"&&u.host()=="localhost";};
        auto channel=new QWebChannel(mainPage);channel->registerObject("native",bridge);mainPage->setWebChannel(channel);
        mainPage->settings()->setAttribute(QWebEngineSettings::LocalContentCanAccessRemoteUrls,false);
        mainPage->settings()->setAttribute(QWebEngineSettings::LocalContentCanAccessFileUrls,false);
        mainPage->settings()->setAttribute(QWebEngineSettings::FullScreenSupportEnabled,true);
        mainPage->settings()->setAttribute(QWebEngineSettings::PlaybackRequiresUserGesture,false);
        mainPage->settings()->setAttribute(QWebEngineSettings::ScrollAnimatorEnabled,false);
        mainPage->settings()->setAttribute(QWebEngineSettings::DnsPrefetchEnabled,false);
        mainPage->settings()->setAttribute(QWebEngineSettings::JavascriptCanAccessClipboard,true);
        mainPage->settings()->setAttribute(QWebEngineSettings::JavascriptCanPaste,true);
        QFile webchannel(":/qtwebchannel/qwebchannel.js");if(!webchannel.open(QIODevice::ReadOnly)){QMessageBox::critical(main,"Empester","Qt WebChannel resources are missing.");return false;}
        addScript(mainPage,"native-ipc","window.__TD3_DECORATIONS__="+js(frameStyle)+";\n"+QString::fromUtf8(webchannel.readAll())+'\n'+textFile(home+"/native-qt/bridge.js"));
        main->drag=[this](QString event){emitEvent(event,QJsonObject{});};
        main->dropped=[this](QStringList paths){emitEvent("tauri://drag-drop",QJsonObject{{"paths",QJsonArray::fromStringList(paths)}});};
        connect(mainPage,&QWebEnginePage::windowCloseRequested,main,&QWidget::close);
        connect(mainPage,&QWebEnginePage::renderProcessTerminated,this,[this](auto,int){if(!closing)QMessageBox::warning(main,"Empester","The page process stopped. Restart the app; your saved settings and backups are intact.");});
        connect(&gameTimer,&QTimer::timeout,this,[this]{
            if(checking)return;
            checking=true;
            request("running_games",{},[this](QJsonObject r){checking=false;if(r.contains("error"))return;bool now=!r["ok"].toArray().isEmpty();if(now&&!wasPlaying){closeSkin();emitEvent("game-started",true);}wasPlaying=now;});
        });gameTimer.start(3000);
        mainPage->load(QUrl("td3app://localhost/index.html"));main->show();
        if(auto screen=main->screen())main->move(screen->availableGeometry().center()-main->rect().center());
        return true;
    }
    void closeSkin() {
        if(!skin)return;
        auto old=skin;skin=nullptr;skinPage=nullptr;downloads.clear();
        old->close();old->deleteLater();emitEvent("skin-popup",false);
        // Delete after the page: release the remote profile and its in-memory caches on every close.
        if(skinProfile){skinProfile->deleteLater();skinProfile=nullptr;}cookies.clear();
        trimTimer.start();
    }
    void openSkin(QString wt,QString tag,QString id) {
        closeSkin();skinWt=wt;++skinSession;
        request("skin_folders",{{"wt",wt}},[this,wt,tag,id,session=skinSession](QJsonObject r){
            if(session!=skinSession){fail(id,"A newer Skin Browser request replaced this one.");return;}
            if(r.contains("error")){fail(id,r["error"].toString());return;}
            if(!skinProfile){
                skinProfile=new QWebEngineProfile("skins",this);
                skinProfile->setPersistentStoragePath(data+"/webview-qt/skins");
                skinProfile->setCachePath(data+"/cache/qt-skins");
                skinProfile->setHttpCacheType(QWebEngineProfile::DiskHttpCache);
                skinProfile->setHttpCacheMaximumSize(32*1024*1024);
                skinProfile->setPersistentCookiesPolicy(QWebEngineProfile::AllowPersistentCookies);
                skinProfile->setSpellCheckEnabled(false);
                connect(skinProfile->cookieStore(),&QWebEngineCookieStore::cookieAdded,this,[this](const QNetworkCookie &c){cookies[c.domain()+c.path()+QString::fromLatin1(c.name())]=c;});
                connect(skinProfile->cookieStore(),&QWebEngineCookieStore::cookieRemoved,this,[this](const QNetworkCookie &c){cookies.remove(c.domain()+c.path()+QString::fromLatin1(c.name()));});
                skinProfile->cookieStore()->loadAllCookies();
                connect(skinProfile,&QWebEngineProfile::downloadRequested,this,[this](QWebEngineDownloadRequest *d){auto url=d->url();d->cancel();if(trusted(url))fetchSkin(url);});
            }
            skin=new View;skin->setWindowTitle("Skin Browser "+tag);skin->setWindowFlags(Qt::Window | (nativeFrame ? Qt::WindowFlags() : Qt::WindowFlags(Qt::FramelessWindowHint)));skin->resize(1180,820);skin->setMinimumSize(760,520);
            skinPage=new Page(skinProfile,skin);skin->setPage(skinPage);
            skin->closed=[this]{if(skin)QTimer::singleShot(0,this,[this]{closeSkin();});};
            skinPage->navigate=[this](const QUrl &u,bool){
                const auto path=u.path();QUrlQuery q(u);
                if(u.fragment()=="a3ext"&&trusted(u)){auto ext=u;ext.setFragment({});request("open_path",{{"path",ext.toString()}},[](auto){});return false;}
                if(trusted(u)&&path.startsWith("/a3close")){QTimer::singleShot(0,this,[this]{closeSkin();});return false;}
                if(trusted(u)&&path.startsWith("/a3use")){emitEvent("skins",QJsonObject{{"kind","use"},{"folder",q.queryItemValue("f",QUrl::FullyDecoded)}});return false;}
                if(trusted(u)&&path.startsWith("/a3pic")){request("skin_picture",{{"wt",skinWt},{"folder",q.queryItemValue("f",QUrl::FullyDecoded)},{"url",q.queryItemValue("u",QUrl::FullyDecoded)}},[](auto){});return false;}
                if(trusted(u)&&(path.startsWith("/dl/")||path.endsWith(".zip",Qt::CaseInsensitive)||path.endsWith(".7z",Qt::CaseInsensitive)||path.endsWith(".rar",Qt::CaseInsensitive))){fetchSkin(u);return false;}
                return QStringList{"https","http","about","blob","data"}.contains(u.scheme());
            };
            addScript(skinPage,"installed-skins",textFile(home+"/native-qt/folders.js").replace("__A3_FOLDERS__",js(r["ok"])));
            addScript(skinPage,"skin-browser",textFile(home+"/native-qt/browser.js"));
            addScript(skinPage,"app-scrollbars","document.addEventListener('DOMContentLoaded',()=>{const s=document.createElement('style');s.textContent="+js(textFile(home+"/frontend/assets/scrollbars.css"))+";document.head.appendChild(s)});");
            skinPage->settings()->setAttribute(QWebEngineSettings::LocalContentCanAccessFileUrls,false);
            skinPage->settings()->setAttribute(QWebEngineSettings::LocalContentCanAccessRemoteUrls,false);
            connect(skinPage,&QWebEnginePage::windowCloseRequested,this,[this]{closeSkin();});
            QString clean=tag.trimmed();while(clean.startsWith('#'))clean.remove(0,1);
            QUrl u("https://live.warthunder.com/feed/camouflages/");if(!clean.isEmpty()){QUrlQuery q;q.addQueryItem("q","#"+clean);u.setQuery(q);}
            skinPage->load(u);skin->show();reply(id);emitEvent("skin-popup",true);
        });
    }
    void fetchSkin(QUrl url) {
        if(!skinPage||downloads.contains(url.toString()))return;
        downloads.insert(url.toString());auto id=++job;auto session=skinSession;
        skinPage->runJavaScript(QString("window.__a3&&window.__a3.start(%1,'')").arg(id));
        QStringList list;
        for(const auto &c:cookies){auto domain=c.domain();if(domain.startsWith('.'))domain.remove(0,1);
            if((url.host()==domain||url.host().endsWith('.'+domain))&&url.path().startsWith(c.path().isEmpty()?"/":c.path())&&(!c.isSecure()||url.scheme()=="https"))list<<QString::fromLatin1(c.name())+'='+QString::fromLatin1(c.value());}
        request("skin_fetch",{{"wt",skinWt},{"url",url.toString()},{"cookie",list.join("; ")},{"job",qint64(id)},{"session",qint64(session)}},[this,url,session](auto){if(session==skinSession)downloads.remove(url.toString());});
    }
    void invoke(QString id,QString cmd,QJsonObject a) {
        if(cmd=="runtime_info"){reply(id,QJsonObject{{"active","qt"},{"qt",true},{"gtk",QFileInfo::exists(launcher)}});return;}
        if(cmd=="backend_info"){reply(id,QJsonObject{{"active",QGuiApplication::platformName()},{"waylandSession",qEnvironmentVariableIsSet("WAYLAND_DISPLAY")}});return;}
        if(cmd=="restart_app"){
            // Launch the common entry point, which reads the saved shell preference. It replaces itself with Qt when selected.
            if(!QProcess::startDetached(launcher,{},home)){fail(id,"Could not restart the app.");return;}reply(id);QTimer::singleShot(0,qApp,&QApplication::quit);return;
        }
        if(cmd=="pick_path"){
            QString chosen;if(a["directory"].toBool())chosen=QFileDialog::getExistingDirectory(main,a["title"].toString(),QDir::homePath());
            else{QStringList exts;for(const auto &e:a["extensions"].toArray())exts<<"*."+e.toString();auto filter=exts.isEmpty()?QString():a["filterName"].toString()+" ("+exts.join(' ')+")";chosen=QFileDialog::getOpenFileName(main,a["title"].toString(),QDir::homePath(),filter);}
            reply(id,chosen.isEmpty()?QJsonValue():QJsonValue(chosen));return;
        }
        if(cmd=="open_skin_browser"){openSkin(a["wt"].toString(),a["tag"].toString(),id);return;}
        if(cmd=="close_skin_browser"){closeSkin();reply(id);return;}
        if(cmd=="mem_trim"){malloc_trim(0);write(id,cmd,a);return;}
        if(cmd.startsWith("plugin:event|")){
            if(cmd=="plugin:event|emit"||cmd=="plugin:event|emit_to"){emitEvent(a["event"].toString(),a["payload"]);reply(id);return;}
        }
        if(cmd.startsWith("plugin:window|")){
            auto op=cmd.mid(QString("plugin:window|").size());auto w=main;
            if(a["label"].toString()=="skins"&&skin)w=skin;
            if(op=="minimize")w->showMinimized();
            else if(op=="maximize")w->showMaximized();
            else if(op=="unmaximize")w->showNormal();
            else if(op=="toggle_maximize"){if(w->isMaximized())w->showNormal();else w->showMaximized();}
            else if(op=="close"||op=="destroy"){if(w==skin)closeSkin();else w->close();}
            else if(op=="start_dragging"){if(w->windowHandle())w->windowHandle()->startSystemMove();}
            else if(op=="start_resize_dragging"){
                const QHash<QString,Qt::Edges> edges{{"North",Qt::TopEdge},{"South",Qt::BottomEdge},{"East",Qt::RightEdge},{"West",Qt::LeftEdge},{"NorthEast",Qt::TopEdge|Qt::RightEdge},{"NorthWest",Qt::TopEdge|Qt::LeftEdge},{"SouthEast",Qt::BottomEdge|Qt::RightEdge},{"SouthWest",Qt::BottomEdge|Qt::LeftEdge}};
                if(w->windowHandle())w->windowHandle()->startSystemResize(edges.value(a["direction"].toString()));
            }
            else if(op=="is_maximized"){reply(id,w->isMaximized());return;}
            else if(op=="is_minimized"){reply(id,w->isMinimized());return;}
            else if(op=="is_fullscreen"){reply(id,w->isFullScreen());return;}
            else if(op=="is_focused"){reply(id,w->isActiveWindow());return;}
            else if(op=="is_visible"){reply(id,w->isVisible());return;}
            else if(op=="is_decorated"){reply(id,!w->windowFlags().testFlag(Qt::FramelessWindowHint));return;}
            else if(op=="scale_factor"){reply(id,w->devicePixelRatioF());return;}
            else if(op=="inner_size"||op=="outer_size"){reply(id,QJsonObject{{"width",w->width()*w->devicePixelRatioF()},{"height",w->height()*w->devicePixelRatioF()}});return;}
            else if(op=="inner_position"||op=="outer_position"){reply(id,QJsonObject{{"x",w->x()*w->devicePixelRatioF()},{"y",w->y()*w->devicePixelRatioF()}});return;}
            else if(op=="set_title")w->setWindowTitle(a["title"].toString());
            else if(op=="set_focus"){w->raise();w->activateWindow();}
            else if(op=="show")w->show();else if(op=="hide")w->hide();
            else if(op=="set_fullscreen"){if(a["fullscreen"].toBool())w->showFullScreen();else w->showNormal();}
            else if(op=="get_all_windows"){QJsonArray out{"main"};if(skin)out.append("skins");reply(id,out);return;}
            else {fail(id,"Unsupported window operation: "+op);return;}
            reply(id);return;
        }
        write(id,cmd,a);
    }
};
void Bridge::invoke(QString id,QString cmd,QString args) {shell->invoke(id,cmd,QJsonDocument::fromJson(args.toUtf8()).object());}

int main(int argc,char **argv) {
    if(argc>1&&QString::fromLocal8Bit(argv[1])=="--check")return 0;
    // Register before QApplication; these schemes never grant local-file access to remote pages.
    for(const auto &name:{QByteArray("td3app"),QByteArray("td3file")}){
        QWebEngineUrlScheme scheme(name);scheme.setSyntax(QWebEngineUrlScheme::Syntax::Host);
        scheme.setFlags(QWebEngineUrlScheme::SecureScheme|QWebEngineUrlScheme::CorsEnabled|QWebEngineUrlScheme::FetchApiAllowed);
        QWebEngineUrlScheme::registerScheme(scheme);
    }
    QString data=qEnvironmentVariable("TD3_DATA_DIR"),home=qEnvironmentVariable("TD3_EXE_DIR");
    if(home.isEmpty())home=QFileInfo(QString::fromLocal8Bit(argv[0])).absolutePath();
    if(data.isEmpty())data=home+"/data";
    QDir().mkpath(data+"/cache");qputenv("XDG_CACHE_HOME",QFile::encodeName(data+"/cache"));
    // All subprocesses inherit this, so the OOM killer prefers the utility over the game.
    QFile oom("/proc/self/oom_score_adj");if(oom.open(QIODevice::WriteOnly))oom.write("500");
    auto settings=QJsonDocument::fromJson(textFile(data+"/settings.json").toUtf8()).object();
    auto backend=qEnvironmentVariable("TD3_BACKEND",settings["backend"].toString("auto"));
    if(backend=="x11")qputenv("QT_QPA_PLATFORM","xcb");
    else if(backend=="wayland"&&qEnvironmentVariableIsSet("WAYLAND_DISPLAY"))qputenv("QT_QPA_PLATFORM","wayland");
    else if(!qEnvironmentVariableIsSet("QT_QPA_PLATFORM")&&qEnvironmentVariableIsSet("WAYLAND_DISPLAY"))qputenv("QT_QPA_PLATFORM","wayland;xcb");
    if(!qEnvironmentVariableIsSet("QTWEBENGINE_CHROMIUM_FLAGS"))
        qputenv("QTWEBENGINE_CHROMIUM_FLAGS","--disable-gpu --enable-low-end-device-mode --js-flags=--optimize-for-size");
    QApplication app(argc,argv);app.setApplicationName("Empester Test Drive");app.setOrganizationName("Empester");
    app.setWindowIcon(QIcon(home+"/native-qt/icon.png"));
    auto launcher=qEnvironmentVariable("TD3_LAUNCHER",home+"/empester-test-drive");
    Shell shell(home,data,home+"/frontend",launcher,settings["windowFrame"].toString("system"));
    if(!shell.start())return 1;
    return app.exec();
}
#include "main.moc"
