// Les fonctions exposées par export_app! dans p-rust/src/lib.rs.
#include <stdint.h>

const uint8_t *ui_ptr(void);
uintptr_t ui_len(void);
void ui_click(uintptr_t id);
uint8_t *ui_input_buffer(uintptr_t len);
void ui_input(uintptr_t id);
const uint8_t *ui_saved_ptr(void);
uintptr_t ui_saved_len(void);
void ui_load(void);
void ui_start(void);
void ui_visible(uint32_t visible);
void ui_take_requests(void);
const uint8_t *ui_requests_ptr(void);
uintptr_t ui_requests_len(void);
void ui_response(uint32_t id, uint32_t status);
