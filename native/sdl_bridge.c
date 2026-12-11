#include <SDL.h>
#include <stdint.h>
#include <stdio.h>

static SDL_Window *window;
static SDL_Renderer *renderer;
static int jump_edge, reset_edge, quit_edge;

int pl_open(void) {
    if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_GAMECONTROLLER) != 0) goto fail;
    const int small = SDL_getenv("PL_SMALL_QA") != NULL;
    window = SDL_CreateWindow("Platformer Lab | Movement test", SDL_WINDOWPOS_CENTERED,
                              SDL_WINDOWPOS_CENTERED, small ? 640 : 960, small ? 360 : 540, SDL_WINDOW_RESIZABLE);
    if (!window) goto fail;
    renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_ACCELERATED | SDL_RENDERER_PRESENTVSYNC);
    if (!renderer) renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_SOFTWARE);
    if (!renderer) goto fail;
    if (SDL_RenderSetLogicalSize(renderer, 960, 540) != 0) goto fail;
    SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_BLEND);
    SDL_Log("renderer initialized");
    return 1;
fail:
    fprintf(stderr, "SDL: %s\n", SDL_GetError());
    if (renderer) SDL_DestroyRenderer(renderer);
    if (window) SDL_DestroyWindow(window);
    SDL_Quit();
    return 0;
}

int pl_poll(void) {
    SDL_Event event;
    jump_edge = reset_edge = quit_edge = 0;
    while (SDL_PollEvent(&event)) {
        if (event.type == SDL_QUIT) quit_edge = 1;
        if (event.type == SDL_KEYDOWN && !event.key.repeat) {
            SDL_Keycode key = event.key.keysym.sym;
            if (key == SDLK_SPACE || key == SDLK_UP || key == SDLK_w) jump_edge = 1;
            if (key == SDLK_r) reset_edge = 1;
            if (key == SDLK_ESCAPE) quit_edge = 1;
        }
    }
    const Uint8 *keys = SDL_GetKeyboardState(NULL);
    int left = keys[SDL_SCANCODE_A] || keys[SDL_SCANCODE_LEFT];
    int right = keys[SDL_SCANCODE_D] || keys[SDL_SCANCODE_RIGHT];
    return left | (right << 1) | (jump_edge << 2) | (reset_edge << 3) | (quit_edge << 4);
}

void pl_rect(float x, float y, float w, float h, uint32_t rgba) {
    SDL_FRect rect = {x, y, w, h};
    SDL_SetRenderDrawColor(renderer, rgba >> 24, rgba >> 16, rgba >> 8, rgba);
    SDL_RenderFillRectF(renderer, &rect);
}
void pl_triangle(float ax, float ay, float bx, float by, float cx, float cy, uint32_t rgba) {
    SDL_Color color = {rgba >> 24, rgba >> 16, rgba >> 8, rgba};
    SDL_Vertex v[3] = {{{ax, ay}, color, {0, 0}}, {{bx, by}, color, {0, 0}},
                       {{cx, cy}, color, {0, 0}}};
    SDL_RenderGeometry(renderer, NULL, v, 3, NULL, 0);
}
void pl_clear(uint32_t rgba) {
    SDL_SetRenderDrawColor(renderer, rgba >> 24, rgba >> 16, rgba >> 8, rgba);
    SDL_RenderClear(renderer);
}
void pl_present(void) { SDL_RenderPresent(renderer); }
void pl_title(const char *title) { SDL_SetWindowTitle(window, title); }
int pl_capture(const char *path) {
    int w, h;
    if (SDL_GetRendererOutputSize(renderer, &w, &h) != 0) return 0;
    SDL_Surface *surface = SDL_CreateRGBSurfaceWithFormat(0, w, h, 32, SDL_PIXELFORMAT_RGBA32);
    if (!surface) return 0;
    int ok = SDL_RenderReadPixels(renderer, NULL, SDL_PIXELFORMAT_RGBA32, surface->pixels,
                                  surface->pitch) == 0 && SDL_SaveBMP(surface, path) == 0;
    SDL_FreeSurface(surface);
    return ok;
}
void pl_close(void) {
    SDL_DestroyRenderer(renderer);
    SDL_DestroyWindow(window);
    SDL_Quit();
}

static SDL_AudioDeviceID audio_device;
int pl_audio_open(void) {
    if (SDL_InitSubSystem(SDL_INIT_AUDIO) != 0) return 0;
    SDL_AudioSpec spec;
    SDL_zero(spec);
    spec.freq = 24000;
    spec.format = AUDIO_S16SYS;
    spec.channels = 2;
    spec.samples = 512;
    audio_device = SDL_OpenAudioDevice(NULL, 0, &spec, NULL, 0);
    if (!audio_device) return 0;
    SDL_PauseAudioDevice(audio_device, 0);
    return 1;
}
uint32_t pl_audio_queued(void) { return SDL_GetQueuedAudioSize(audio_device); }
int pl_audio_queue(const int16_t *samples, uint32_t count) {
    return SDL_QueueAudio(audio_device, samples, count * sizeof(int16_t)) == 0;
}
void pl_audio_close(void) {
    if (audio_device) SDL_CloseAudioDevice(audio_device);
    audio_device = 0;
}
