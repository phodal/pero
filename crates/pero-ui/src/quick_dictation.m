#import <AVFoundation/AVFoundation.h>
#import <Speech/Speech.h>

// One recognizer per listening picker. Never start until the mic was clicked.
// The task owns audio only until stopped; no file or network fallback.
@interface PeroDictation : NSObject
@property SFSpeechRecognizer *recognizer;
@property AVAudioEngine *engine;
@property SFSpeechAudioBufferRecognitionRequest *request;
@property SFSpeechRecognitionTask *task;
@property (copy) NSString *transcript;
@property int state;
@end
@implementation PeroDictation
- (void)stop {
    if (self.engine) {
        [self.engine.inputNode removeTapOnBus:0];
        [self.engine stop];
        self.engine = nil;
        [self.request endAudio];
    }
    [self.task cancel];
    self.task = nil;
}
- (void)listen {
    if (!self.recognizer.supportsOnDeviceRecognition || !self.recognizer.available) {
        self.state = -1;
        return;
    }
    AVAudioEngine *engine = [AVAudioEngine new];
    AVAudioInputNode *input = engine.inputNode;
    AVAudioFormat *format = [input outputFormatForBus:0];
    if (!format.channelCount || !format.sampleRate) { self.state = -1; return; }
    SFSpeechAudioBufferRecognitionRequest *request = [SFSpeechAudioBufferRecognitionRequest new];
    request.requiresOnDeviceRecognition = YES;
    request.shouldReportPartialResults = YES;
    self.request = request;
    self.engine = engine;
    __weak PeroDictation *weak = self;
    self.task = [self.recognizer recognitionTaskWithRequest:request resultHandler:^(SFSpeechRecognitionResult *result, NSError *error) {
        dispatch_async(dispatch_get_main_queue(), ^{
            PeroDictation *session = weak;
            if (!session.engine) return;
            if (result) session.transcript = result.bestTranscription.formattedString;
            if (error || result.final) {
                session.state = error ? -1 : 2;
                [session stop];
            }
        });
    }];
    [input installTapOnBus:0 bufferSize:1024 format:format block:^(AVAudioPCMBuffer *buffer, AVAudioTime *time) {
        [request appendAudioPCMBuffer:buffer];
    }];
    if (![engine startAndReturnError:NULL]) { self.state = -1; [self stop]; }
    else self.state = 1;
}
@end

void *pero_dictate(const char *locale) {
    if (![NSBundle.mainBundle objectForInfoDictionaryKey:@"NSMicrophoneUsageDescription"] ||
        ![NSBundle.mainBundle objectForInfoDictionaryKey:@"NSSpeechRecognitionUsageDescription"]) return NULL;
    PeroDictation *session = [PeroDictation new];
    session.recognizer = [[SFSpeechRecognizer alloc] initWithLocale:
        [NSLocale localeWithLocaleIdentifier:[NSString stringWithUTF8String:locale]]];
    if (!session.recognizer.supportsOnDeviceRecognition) return NULL;
    __weak PeroDictation *weak = session;
    [SFSpeechRecognizer requestAuthorization:^(SFSpeechRecognizerAuthorizationStatus status) {
        if (status != SFSpeechRecognizerAuthorizationStatusAuthorized) {
            dispatch_async(dispatch_get_main_queue(), ^{ weak.state = -1; });
            return;
        }
        if (!weak) return;
        [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio completionHandler:^(BOOL ok) {
            dispatch_async(dispatch_get_main_queue(), ^{
                if (ok) [weak listen];
                else weak.state = -1;
            });
        }];
    }];
    return (__bridge_retained void *)session;
}
const char *pero_transcript(void *handle, int *state) {
    PeroDictation *session = (__bridge PeroDictation *)handle;
    *state = session.state;
    return session.transcript.UTF8String;
}
void pero_stop_dictation(void *handle) {
    PeroDictation *session = (__bridge_transfer PeroDictation *)handle;
    [session stop];
}
