/* Host Android's own Keymaster 4 compatibility service in the 12X recovery.
 * No storage access, credential handling or fallback to a software security level.
 */
#include <dlfcn.h>
#include <string.h>
#include <sys/system_properties.h>
#include <unistd.h>
int main(int argc, char **argv) {
    const int probe = argc==2 && !strcmp(argv[1], "--check-libraries");
    if (!probe) {
        char model[PROP_VALUE_MAX]={0};
        if (argc!=1 || getuid()!=1000) return 2;
        if (__system_property_get("ro.product.vendor.device", model)<=0 || strcmp(model,"psyche")) return 3;
    }
    /* Use the installed HIDL client with its hardware service manager.
     * Keep the recovery Binder libraries first for the local AIDL endpoint. */
    void *hidl=dlopen("/mnt/system/system/lib64/libhidlbase.so", RTLD_NOW|RTLD_GLOBAL);
    if (!hidl) return 7;
    void *lib=dlopen("/mnt/system/system/lib64/libkm_compat_service.so",RTLD_NOW|RTLD_LOCAL);
    if (!lib) return 4;
    int (*start)(void)=(int(*)(void))dlsym(lib,"addKeyMintDeviceService");
    void (*begin)(void)=(void(*)(void))dlsym(lib,"ABinderProcess_startThreadPool");
    void (*join)(void)=(void(*)(void))dlsym(lib,"ABinderProcess_joinThreadPool");
    if (!start || !begin || !join) return 5;
    if (probe) return 0;
    begin();
    int status = start();
    if (status != 0) return 10 + (status & 63);
    join();
    return 6;
}
