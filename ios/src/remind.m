// The optional morning reminder, as notifications that the phone shows by itself. Nothing goes over the network.
#import <TargetConditionals.h>

typedef void (*lgtm_answer)(void *context, int allowed);

#if TARGET_OS_IOS
#import <UIKit/UIKit.h>
#import <UserNotifications/UserNotifications.h>

// Replaces every reminder with the ones in `json`: a list of {"on": [year, month, day, hour, minute], "title", "body"}.
// With `ask`, the phone asks for permission if it hasn't yet. Calls `done` once, on another thread, with whether
// reminders are allowed. Call this from one thread only.
void lgtm_remind(const char *json, int ask, void *context, lgtm_answer done) {
  @autoreleasepool {
    static _Atomic unsigned long latest;
    unsigned long mine = ++latest;
    NSArray *list = [NSJSONSerialization JSONObjectWithData:[@(json) dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil];
    UNUserNotificationCenter *center = UNUserNotificationCenter.currentNotificationCenter;
    [center removeAllPendingNotificationRequests];
    [center removeAllDeliveredNotifications];
    void (^plan)(BOOL) = ^(BOOL allowed) {
      // Something newer was asked for while the phone was answering.
      if (allowed && mine == latest) {
        for (NSDictionary *one in list) {
          NSArray<NSNumber *> *on = one[@"on"];
          NSDateComponents *when = [NSDateComponents new];
          when.year = on[0].integerValue; when.month = on[1].integerValue; when.day = on[2].integerValue;
          when.hour = on[3].integerValue; when.minute = on[4].integerValue;
          UNMutableNotificationContent *content = [UNMutableNotificationContent new];
          content.title = one[@"title"]; content.body = one[@"body"]; content.sound = UNNotificationSound.defaultSound;
          UNNotificationTrigger *trigger = [UNCalendarNotificationTrigger triggerWithDateMatchingComponents:when repeats:NO];
          NSString *name = [NSString stringWithFormat:@"morning-%@-%@-%@", on[0], on[1], on[2]];
          [center addNotificationRequest:[UNNotificationRequest requestWithIdentifier:name content:content trigger:trigger] withCompletionHandler:nil];
        }
      }
      done(context, allowed);
    };
    if (ask) {
      [center requestAuthorizationWithOptions:UNAuthorizationOptionAlert | UNAuthorizationOptionSound
                            completionHandler:^(BOOL granted, NSError *error) { plan(granted); }];
    } else {
      [center getNotificationSettingsWithCompletionHandler:^(UNNotificationSettings *settings) {
        plan(settings.authorizationStatus == UNAuthorizationStatusAuthorized || settings.authorizationStatus == UNAuthorizationStatusProvisional);
      }];
    }
  }
}

// Opens this app's page in the phone's Settings.
void lgtm_settings(void) {
  dispatch_async(dispatch_get_main_queue(), ^{
    [UIApplication.sharedApplication openURL:[NSURL URLWithString:UIApplicationOpenSettingsURLString] options:@{} completionHandler:nil];
  });
}

#else
// The tests run on a Mac and never plan a reminder.
void lgtm_remind(const char *json, int ask, void *context, lgtm_answer done) { done(context, 0); }
void lgtm_settings(void) {}
#endif
