// Rust(crates/widget/src/lib.rs)가 내보내는 함수들. 두 파일을 함께 고친다.
#include <stddef.h>
#include <stdint.h>

typedef struct {
  uint8_t *ptr;
  size_t len;
} MallangBytes;

MallangBytes mallang_widget_png(const char *style, float level, int64_t state, uint32_t width);
MallangBytes mallang_widget_lock_png(const char *style, float level, int64_t state, uint32_t width);
void mallang_bytes_free(MallangBytes bytes);
char *mallang_widget_info(const char *style, float level, int64_t state);
void mallang_string_free(char *text);
