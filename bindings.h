#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

typedef enum CompatibilityLayer {
  CompatibilityLayer_Unknown = -1,
  CompatibilityLayer_Native = 0,
  CompatibilityLayer_Wine = 1,
  CompatibilityLayer_Proton = 2,
} CompatibilityLayer;

typedef struct OsInfo OsInfo;

typedef struct Virtualization {
  bool is_vm;
  bool is_container;
} Virtualization;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

struct OsInfo *os_info_new(void);

void os_info_free(struct OsInfo *ptr);

char *os_info_username(const struct OsInfo *info);

enum CompatibilityLayer os_info_compatibility_layer(const struct OsInfo *info);

bool os_info_virtualization(const struct OsInfo *info, struct Virtualization *out);

void os_info_free_string(char *ptr);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus
