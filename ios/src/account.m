// The system's login sheets: a login page for Google and GitHub, and Sign in with Apple.
// Both call `done` once. The status is 1 when it worked, 0 when the person closed the sheet, and -1 when it failed.
#import <Foundation/Foundation.h>
#import <TargetConditionals.h>

typedef void (*lgtm_done)(void *context, long status, const void *bytes, unsigned long length);

static void finish(void *context, lgtm_done done, long status, NSString *text) {
  NSData *data = [text dataUsingEncoding:NSUTF8StringEncoding];
  done(context, status, data.bytes, data.length);
}

#if TARGET_OS_IPHONE
#import <AuthenticationServices/AuthenticationServices.h>
#import <UIKit/UIKit.h>
#import <dlfcn.h>

// Loaded when someone logs in, because loading it with the app would make every opening slower.
static Class service(NSString *name) {
  dlopen("/System/Library/Frameworks/AuthenticationServices.framework/AuthenticationServices", RTLD_LAZY);
  return NSClassFromString(name);
}

static UIWindow *window(void) {
  UIWindow *any = nil;
  for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
    if (![scene isKindOfClass:UIWindowScene.class]) continue;
    for (UIWindow *w in ((UIWindowScene *)scene).windows) {
      if (w.isKeyWindow) return w;
      if (!any) any = w;
    }
  }
  return any;
}

// Shows one sheet, and answers once.
@interface LGTMLogin : NSObject <ASWebAuthenticationPresentationContextProviding, ASAuthorizationControllerDelegate, ASAuthorizationControllerPresentationContextProviding>
@end

static LGTMLogin *current; // Keeps the sheet's helper until the sheet has gone. Only used on the main thread.

@implementation LGTMLogin {
  void *_context;
  lgtm_done _done;
  id _sheet;
}
- (instancetype)initWithContext:(void *)context done:(lgtm_done)done {
  if ((self = [super init])) { _context = context; _done = done; }
  return self;
}
- (void)end:(long)status with:(NSString *)text {
  if (!_done) return;
  lgtm_done done = _done;
  _done = NULL;
  finish(_context, done, status, text);
  if (current == self) current = nil;
}
- (void)page:(NSURL *)url scheme:(NSString *)scheme {
  __weak LGTMLogin *me = self;
  ASWebAuthenticationSession *s = [[service(@"ASWebAuthenticationSession") alloc] initWithURL:url callbackURLScheme:scheme completionHandler:^(NSURL *back, NSError *error) {
    dispatch_async(dispatch_get_main_queue(), ^{
      if (back) [me end:1 with:back.absoluteString];
      else [me end:error.code == ASWebAuthenticationSessionErrorCodeCanceledLogin ? 0 : -1 with:nil];
    });
  }];
  s.presentationContextProvider = self;
  _sheet = s;
  if (![s start]) [self end:-1 with:nil];
}
- (void)apple:(NSString *)nonce {
  ASAuthorizationAppleIDRequest *request = [[[service(@"ASAuthorizationAppleIDProvider") alloc] init] createRequest];
  request.requestedScopes = @[ @"email" ]; // ASAuthorizationScopeEmail, without linking the framework.
  request.nonce = nonce;
  ASAuthorizationController *c = [[service(@"ASAuthorizationController") alloc] initWithAuthorizationRequests:@[ request ]];
  c.delegate = self;
  c.presentationContextProvider = self;
  _sheet = c;
  [c performRequests];
}
- (ASPresentationAnchor)presentationAnchorForWebAuthenticationSession:(ASWebAuthenticationSession *)session { return window(); }
- (ASPresentationAnchor)presentationAnchorForAuthorizationController:(ASAuthorizationController *)controller { return window(); }
- (void)authorizationController:(ASAuthorizationController *)controller didCompleteWithAuthorization:(ASAuthorization *)authorization {
  ASAuthorizationAppleIDCredential *c = (ASAuthorizationAppleIDCredential *)authorization.credential;
  if (![(id)c isKindOfClass:service(@"ASAuthorizationAppleIDCredential")] || !c.identityToken || !c.authorizationCode) { [self end:-1 with:nil]; return; }
  NSString *token = [[NSString alloc] initWithData:c.identityToken encoding:NSUTF8StringEncoding];
  NSString *code = [[NSString alloc] initWithData:c.authorizationCode encoding:NSUTF8StringEncoding];
  [self end:1 with:[NSString stringWithFormat:@"%@\n%@", token, code]];
}
- (void)authorizationController:(ASAuthorizationController *)controller didCompleteWithError:(NSError *)error {
  [self end:error.code == ASAuthorizationErrorCanceled ? 0 : -1 with:nil];
}
@end

static void show(void *context, lgtm_done done, void (^how)(LGTMLogin *)) {
  dispatch_async(dispatch_get_main_queue(), ^{
    if (current || !window()) { finish(context, done, -1, nil); return; }
    current = [[LGTMLogin alloc] initWithContext:context done:done];
    how(current);
  });
}

void lgtm_page(const char *url, const char *scheme, void *context, lgtm_done done) {
  NSURL *to = [NSURL URLWithString:@(url)];
  NSString *back = @(scheme);
  if (!to) { finish(context, done, -1, nil); return; }
  show(context, done, ^(LGTMLogin *login) { [login page:to scheme:back]; });
}
void lgtm_apple(const char *nonce, void *context, lgtm_done done) {
  NSString *copy = @(nonce);
  show(context, done, ^(LGTMLogin *login) { [login apple:copy]; });
}

#else // The Mac only runs the tests, which bring their own phone.
void lgtm_page(const char *url, const char *scheme, void *context, lgtm_done done) { finish(context, done, -1, nil); }
void lgtm_apple(const char *nonce, void *context, lgtm_done done) { finish(context, done, -1, nil); }
#endif
