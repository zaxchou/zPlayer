// The main thread is exclusively responsible for AppKit and rendering.
// Never wait on the mpv playback thread from a UI callback.
#import <AppKit/AppKit.h>
#import <OpenGL/gl3.h>
#include <mpv/client.h>
#include <mpv/render_gl.h>
#include <stdatomic.h>
#include <dlfcn.h>

static mpv_handle *player;
static mpv_render_context *renderer;
static NSWindow *window;
static NSMutableArray<NSURL *> *pending;
static atomic_int scale = 1, mx = -1, my = -1;
static atomic_bool full, attached, redraw;
static void (*worker)(void);

static void command(NSArray<NSString *> *args) {
    if (!player || args.count > 7) return;
    const char *argv[8] = {};
    for (NSUInteger i=0; i<args.count; ++i) argv[i]=args[i].UTF8String;
    mpv_command_async(player, 0, argv);
}
static void action(NSString *key) { command(@[@"script-message",key]); }
static void openFiles(NSArray<NSURL *> *urls) {
    if (!player) { [pending addObjectsFromArray:urls]; return; }
    BOOL append=NO;
    for (NSURL *url in urls) {
        if (!url.isFileURL || !url.path.length) continue;
        NSString *ext=url.pathExtension.lowercaseString;
        if ([@[@"srt",@"ass",@"ssa",@"vtt",@"sub",@"sup",@"idx"] containsObject:ext]) {
            command(@[@"sub-add",url.path,@"select"]);
        } else {
            command(@[@"loadfile",url.path,append ? @"append" : @"replace"]);
            append=YES;
        }
    }
    if (append) command(@[@"set",@"pause",@"no"]);
    [window makeKeyAndOrderFront:nil];
}
static void *glFunction(void *unused, const char *name) {return dlsym(RTLD_DEFAULT,name);}
static void update(void *unused) {
    if (atomic_exchange(&redraw,true)) return;
    dispatch_async(dispatch_get_main_queue(), ^{
        redraw=false;
        if (renderer && (mpv_render_context_update(renderer)&MPV_RENDER_UPDATE_FRAME))
            [window.contentView setNeedsDisplay:YES];
    });
}

@interface PlayerView : NSOpenGLView <NSDraggingDestination>
@property(strong) NSTrackingArea *tracking;
@property(strong) NSMutableDictionary<NSNumber *,NSString *> *keys;
@property BOOL doubleClicked;
@end

@implementation PlayerView
- (BOOL)acceptsFirstResponder {return YES;}
- (BOOL)acceptsFirstMouse:(NSEvent *)e {return YES;}
- (void)drawRect:(NSRect)rect {
    if (!renderer) return;
    [self.openGLContext makeCurrentContext];
    NSSize size=[self convertRectToBacking:self.bounds].size;
    if (size.width<1 || size.height<1) return;
    mpv_opengl_fbo fb={0,(int)size.width,(int)size.height,0};
    int flip=1;
    mpv_render_param params[]={
        {MPV_RENDER_PARAM_OPENGL_FBO,&fb},{MPV_RENDER_PARAM_FLIP_Y,&flip},{0}
    };
    int rc=mpv_render_context_render(renderer,params);
    if (rc<0) {fprintf(stderr,"Render failed: %d\n",rc);return;}
    [self.openGLContext flushBuffer];
    mpv_render_context_report_swap(renderer);
}
- (void)reshape {
    [super reshape];
    if (self.window) scale=(int)self.window.backingScaleFactor;
    self.needsDisplay=YES;
}
- (void)updateTrackingAreas {
    [super updateTrackingAreas];
    if (self.tracking) [self removeTrackingArea:self.tracking];
    self.tracking=[[NSTrackingArea alloc] initWithRect:NSZeroRect
        options:NSTrackingMouseMoved|NSTrackingActiveInKeyWindow|NSTrackingInVisibleRect|NSTrackingMouseEnteredAndExited
        owner:self userInfo:nil];
    [self addTrackingArea:self.tracking];
}
- (void)point:(NSEvent *)e {
    NSPoint p=[self convertPoint:e.locationInWindow fromView:nil];
    mx=(int)(p.x*self.window.backingScaleFactor);
    my=(int)((self.bounds.size.height-p.y)*self.window.backingScaleFactor);
}
- (void)mouseMoved:(NSEvent *)e {[self point:e];action(@"move");}
- (void)mouseDragged:(NSEvent *)e {[self mouseMoved:e];}
- (void)mouseExited:(NSEvent *)e {action(@"leave");}
- (void)mouseDown:(NSEvent *)e {
    [self point:e]; self.doubleClicked=e.clickCount==2;
    action(self.doubleClicked ? @"double":@"press");
}
- (void)mouseUp:(NSEvent *)e {[self point:e]; if (!self.doubleClicked) action(@"click");}
- (void)rightMouseDown:(NSEvent *)e {[self point:e];action(@"right-button");}
- (void)otherMouseDown:(NSEvent *)e {
    [self point:e];
    switch (e.buttonNumber) {
        case 2: action(@"middle-button"); break;
        case 3: action(@"side-back"); break;
        case 4: action(@"side-forward"); break;
    }
}
- (void)scrollWheel:(NSEvent *)e {
    [self point:e];
    if (e.scrollingDeltaY!=0) action(e.scrollingDeltaY>0?@"wheel-up":@"wheel-down");
}
- (void)keyDown:(NSEvent *)e {
    if (e.isARepeat || !e.charactersIgnoringModifiers.length) return;
    NSString *key=e.charactersIgnoringModifiers;
    unichar c=[key characterAtIndex:0];
    switch(c) {
        case NSLeftArrowFunctionKey:key=@"LEFT";break;
        case NSRightArrowFunctionKey:key=@"RIGHT";break;
        case NSUpArrowFunctionKey:key=@"UP";break;
        case NSDownArrowFunctionKey:key=@"DOWN";break;
        case NSHomeFunctionKey:key=@"HOME";break;
        case NSPageUpFunctionKey:key=@"PGUP";break;
        case NSPageDownFunctionKey:key=@"PGDWN";break;
        case 127:key=@"BS";break;
        case 27:key=@"ESC";break;
        case 13:key=@"ENTER";break;
        case 9: case 25:key=@"TAB";break;
        case 32:key=@"SPACE";break;
        default:
            if (c>=NSF1FunctionKey && c<=NSF12FunctionKey)
                key=[NSString stringWithFormat:@"F%d",c-NSF1FunctionKey+1];
    }
    if ((e.modifierFlags&NSEventModifierFlagShift) && key.length>1)
        key=[@"Shift+" stringByAppendingString:key];
    if (e.modifierFlags&(NSEventModifierFlagControl|NSEventModifierFlagCommand))
        key=[@"Ctrl+" stringByAppendingString:key];
    self.keys[@(e.keyCode)]=key;
    command(@[@"keydown",key]);
}
- (void)keyUp:(NSEvent *)e {
    NSString *key=self.keys[@(e.keyCode)];
    if (key) command(@[@"keyup",key]);
    [self.keys removeObjectForKey:@(e.keyCode)];
}
- (NSDragOperation)draggingEntered:(id<NSDraggingInfo>)sender {return NSDragOperationCopy;}
- (BOOL)performDragOperation:(id<NSDraggingInfo>)sender {
    NSArray *urls=[sender.draggingPasteboard readObjectsForClasses:@[NSURL.class]
        options:@{NSPasteboardURLReadingFileURLsOnlyKey:@YES}];
    openFiles(urls);return urls.count>0;
}
@end

// Borderless and mini windows must continue accepting keyboard input.
@interface PlayerWindow : NSWindow
@end
@implementation PlayerWindow
- (BOOL)canBecomeKeyWindow {return YES;}
@end

@interface Delegate : NSObject <NSApplicationDelegate,NSWindowDelegate>
@end
@implementation Delegate
- (void)applicationDidFinishLaunching:(NSNotification *)note {
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0), ^{
        @autoreleasepool {worker();}
        dispatch_async(dispatch_get_main_queue(), ^{[NSApp terminate:nil];});
    });
}
- (void)application:(NSApplication *)app openURLs:(NSArray<NSURL *> *)urls {openFiles(urls);}
- (BOOL)applicationShouldHandleReopen:(NSApplication *)app hasVisibleWindows:(BOOL)flag {
    [window makeKeyAndOrderFront:nil];return YES;
}
- (NSApplicationTerminateReply)applicationShouldTerminate:(NSApplication *)sender {
    if (!player) return NSTerminateNow;
    action(@"quit");return NSTerminateCancel;
}
- (BOOL)windowShouldClose:(NSWindow *)sender {action(@"quit");return NO;}
- (void)windowDidEnterFullScreen:(NSNotification *)n {full=true;}
- (void)windowDidExitFullScreen:(NSNotification *)n {full=false;}
- (void)windowDidResignKey:(NSNotification *)n {
    PlayerView *view=(PlayerView *)window.contentView;
    [view.keys removeAllObjects];command(@[@"keyup"]);
}
- (void)menuAction:(NSMenuItem *)sender {action(sender.representedObject);}
@end

void zp_run(void (*start)(void)) {
    @autoreleasepool {
        worker=start;
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        pending=[NSMutableArray array];
        __attribute__((objc_precise_lifetime)) Delegate *delegate=[Delegate new];
        NSApp.delegate=delegate;
        NSMenu *bar=[NSMenu new];
        NSMenu *app=[[NSMenu alloc] initWithTitle:@"zPlayer"];
        [bar addItemWithTitle:@"zPlayer" action:nil keyEquivalent:@""].submenu=app;
        [app addItemWithTitle:@"Quit zPlayer" action:@selector(terminate:) keyEquivalent:@"q"];
        NSMenu *files=[[NSMenu alloc] initWithTitle:@"File"];
        [bar addItemWithTitle:@"File" action:nil keyEquivalent:@""].submenu=files;
        for (NSArray *row in @[@[@"Open…",@"o",@"open"],@[@"Load Subtitles…",@"s",@"addsub"],
                               @[@"Playlist",@"l",@"playlist"],@[@"Settings…",@",",@"settings"]]) {
            NSMenuItem *item=[files addItemWithTitle:row[0] action:@selector(menuAction:) keyEquivalent:row[1]];
            item.target=delegate;item.representedObject=row[2];
        }
        [files addItemWithTitle:@"Close Window" action:@selector(performClose:) keyEquivalent:@"w"];
        for (NSArray *row in @[@[@"About & Updates",@"",@"about"],@[@"Shortcuts",@"?",@"help"],
                               @[@"Fullscreen",@"f",@"full"]]) {
            NSMenuItem *item=[files addItemWithTitle:row[0] action:@selector(menuAction:) keyEquivalent:row[1]];
            item.target=delegate;
            item.representedObject=row[2];
            if ([row[2] isEqual:@"full"]) item.keyEquivalentModifierMask=NSEventModifierFlagCommand|NSEventModifierFlagControl;
        }
        NSApp.mainMenu=bar;
        [NSApp run];
    }
}
int zp_attach(mpv_handle *ctx) {
    __block int rc=-1;
    dispatch_sync(dispatch_get_main_queue(), ^{
        NSRect frame=NSScreen.mainScreen.visibleFrame;
        CGFloat width=MIN(1040,MIN(frame.size.width*.86,frame.size.height*1.42));
        NSRect rect=NSMakeRect(0,0,width,width*9/16);
        window=[[PlayerWindow alloc] initWithContentRect:rect styleMask:NSWindowStyleMaskTitled|
            NSWindowStyleMaskClosable|NSWindowStyleMaskMiniaturizable|NSWindowStyleMaskResizable
            backing:NSBackingStoreBuffered defer:NO];
        window.releasedWhenClosed=NO;
        window.title=@"zPlayer";window.contentMinSize=NSMakeSize(480,300);
        window.delegate=(id<NSWindowDelegate>)NSApp.delegate;
        window.acceptsMouseMovedEvents=YES;
        NSOpenGLPixelFormatAttribute attrs[]={NSOpenGLPFAOpenGLProfile,NSOpenGLProfileVersion3_2Core,
            NSOpenGLPFADoubleBuffer,NSOpenGLPFAColorSize,24,0};
        NSOpenGLPixelFormat *fmt=[[NSOpenGLPixelFormat alloc] initWithAttributes:attrs];
        PlayerView *view=[[PlayerView alloc] initWithFrame:rect pixelFormat:fmt];
        if (!view.openGLContext) return;
        view.keys=[NSMutableDictionary dictionary];
        view.wantsBestResolutionOpenGLSurface=YES;
        [view registerForDraggedTypes:@[NSPasteboardTypeFileURL]];
        window.contentView=view;
        [window makeFirstResponder:view];
        [window center];
        [view.openGLContext makeCurrentContext];
        mpv_opengl_init_params gl={.get_proc_address=glFunction};
        mpv_render_param params[]={{MPV_RENDER_PARAM_API_TYPE,MPV_RENDER_API_TYPE_OPENGL},
                                    {MPV_RENDER_PARAM_OPENGL_INIT_PARAMS,&gl},{0}};
        rc=mpv_render_context_create(&renderer,ctx,params);
        if (rc<0) return;
        player=ctx;
        attached=true;
        scale=(int)window.backingScaleFactor;
        mpv_render_context_set_update_callback(renderer,update,NULL);
        [window makeKeyAndOrderFront:nil];
        [NSApp activateIgnoringOtherApps:YES];
    });
    return rc;
}
void zp_menu(const char *const *labels) {
    dispatch_sync(dispatch_get_main_queue(), ^{
        NSMenu *app=[NSApp.mainMenu itemAtIndex:0].submenu;
        NSMenu *files=[NSApp.mainMenu itemAtIndex:1].submenu;
        [app itemAtIndex:0].title=@(labels[0]);
        files.title=@(labels[1]);
        [NSApp.mainMenu itemAtIndex:1].title=files.title;
        for (int i=0;i<8;i++) [files itemAtIndex:i].title=@(labels[i+2]);
    });
}
void zp_ready(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (pending.count && player) {openFiles(pending);[pending removeAllObjects];}
    });
}
void zp_detach(mpv_handle *ctx) {
    if (!attached) return;
    dispatch_sync(dispatch_get_main_queue(), ^{
        if (ctx!=player) return;
        player=NULL;attached=false;
        [[(PlayerView *)window.contentView openGLContext] makeCurrentContext];
        mpv_render_context_set_update_callback(renderer,NULL,NULL);
        mpv_render_context_free(renderer);renderer=NULL;
        [window orderOut:nil];
    });
}
void zp_window(const char *key,const char *value) {
    if (!attached) return;
    dispatch_sync(dispatch_get_main_queue(), ^{
        BOOL enabled=!strcmp(value,"yes");
        if (!strcmp(key,"title")) window.title=[NSString stringWithFormat:@"%@ · zPlayer",@(value)];
        if (!strcmp(key,"fullscreen") && (!strcmp(value,"toggle") || enabled!=full))
            [window toggleFullScreen:nil];
        if (!strcmp(key,"ontop")) {
            if (!strcmp(value,"toggle")) enabled=window.level!=NSFloatingWindowLevel;
            window.level=enabled?NSFloatingWindowLevel:NSNormalWindowLevel;
        }
        if (!strcmp(key,"border") && !full) {
            if (enabled) window.styleMask|=NSWindowStyleMaskTitled;
            else window.styleMask&=~NSWindowStyleMaskTitled;
        }
        if (!strcmp(key,"window-scale")) {
            static NSRect previous;
            if (NSIsEmptyRect(previous)) {
                previous=window.frame;
                window.contentMinSize=NSMakeSize(240,135);
                CGFloat ratio=window.contentView.bounds.size.height/window.contentView.bounds.size.width;
                [window setContentSize:NSMakeSize(448,MIN(360,448*ratio))];
            } else {
                window.contentMinSize=NSMakeSize(480,300);
                [window setFrame:previous display:YES];
                previous=NSZeroRect;
            }
        }
    });
}
double zp_scale(void) {return scale;}
bool zp_fullscreen(void) {return full;}
void zp_pointer(double *x,double *y) {*x=mx;*y=my;}
const char *zp_locale(void) {
    static char lang[96];
    static dispatch_once_t once;
    dispatch_once(&once, ^{strlcpy(lang,NSLocale.preferredLanguages.firstObject.UTF8String?:"en",sizeof lang);});
    return lang;
}
void zp_alert(const char *message) {
    if (!NSApp) return;
    dispatch_sync(dispatch_get_main_queue(), ^{
        NSAlert *alert=[NSAlert new];alert.messageText=@"zPlayer";
        alert.informativeText=@(message);[alert runModal];
    });
}
void zp_picker(int mode,const char *title,void *dst,void (*push)(void *,const char *)) {
    dispatch_sync(dispatch_get_main_queue(), ^{
        NSSavePanel *panel=mode==2?[NSSavePanel savePanel]:[NSOpenPanel openPanel];
        panel.title=@(title);
        if (mode==2) panel.nameFieldStringValue=@"Playlist.m3u8";
        else ((NSOpenPanel *)panel).allowsMultipleSelection=mode==0;
        if ([panel runModal]!=NSModalResponseOK) return;
        NSArray *urls=mode==2?@[panel.URL]:((NSOpenPanel *)panel).URLs;
        for (NSURL *url in urls) push(dst,url.path.UTF8String);
    });
}
