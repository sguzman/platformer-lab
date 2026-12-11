#include <SDL.h>
#include <stdint.h>
#include <stdio.h>

static SDL_Window *window;
static SDL_Renderer *renderer;
static SDL_GameController *controller;
static float click_x, click_y;
static void connect_controller(void) {
    if (controller) return;
    for (int i = 0; i < SDL_NumJoysticks(); i++) {
        if (SDL_IsGameController(i)) {
            controller = SDL_GameControllerOpen(i);
            if (controller) break;
        }
    }
}

int pl_open(void) {
    if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_GAMECONTROLLER) != 0) goto fail;
    const int small = SDL_getenv("PL_SMALL_QA") != NULL;
    int width = small ? 640 : 960, height = small ? 360 : 540;
    const char *size = SDL_getenv("PL_VIEWPORT");
    if (size) {
        int w, h;
        char extra;
        if (sscanf(size, "%dx%d%c", &w, &h, &extra) != 2 || w < 640 || h < 360 ||
            w > 3840 || h > 2160) {
            fprintf(stderr, "Invalid PL_VIEWPORT (expected WIDTHxHEIGHT, 640x360 to 3840x2160)\n");
            goto fail;
        }
        width = w; height = h;
    }
    window = SDL_CreateWindow("Platformer Lab | Movement test", SDL_WINDOWPOS_CENTERED,
                              SDL_WINDOWPOS_CENTERED, width, height, SDL_WINDOW_RESIZABLE | SDL_WINDOW_ALLOW_HIGHDPI);
    if (!window) goto fail;
    renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_ACCELERATED | SDL_RENDERER_PRESENTVSYNC);
    if (!renderer) renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_SOFTWARE);
    if (!renderer) goto fail;
    if (SDL_RenderSetLogicalSize(renderer, 960, 540) != 0) goto fail;
    SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_BLEND);
    connect_controller();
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
    int edges = 0;
    while (SDL_PollEvent(&event)) {
        if (event.type == SDL_QUIT) edges |= 16;
        if (event.type == SDL_MOUSEBUTTONDOWN && event.button.button == SDL_BUTTON_LEFT) {
            /* SDL logical-size event filter already converts mouse coordinates. */
            click_x = (float)event.button.x; click_y = (float)event.button.y;
            edges |= 2048;
        }
        if (event.type == SDL_CONTROLLERDEVICEADDED) connect_controller();
        if (event.type == SDL_CONTROLLERDEVICEREMOVED && controller &&
            SDL_JoystickInstanceID(SDL_GameControllerGetJoystick(controller)) == event.cdevice.which) {
            SDL_GameControllerClose(controller); controller = NULL; connect_controller();
        }
        if (event.type == SDL_KEYDOWN && !event.key.repeat) {
            SDL_Keycode key = event.key.keysym.sym;
            if (key == SDLK_SPACE || key == SDLK_UP || key == SDLK_w) edges |= 4;
            if (key == SDLK_e || key == SDLK_RETURN) edges |= 4096;
            if (key == SDLK_r) edges |= 8;
            if (key == SDLK_ESCAPE) edges |= 32;
            if (key == SDLK_UP || key == SDLK_w) edges |= 64;
            if (key == SDLK_DOWN || key == SDLK_s) edges |= 128;
            if (key == SDLK_LEFT || key == SDLK_a) edges |= 256;
            if (key == SDLK_RIGHT || key == SDLK_d) edges |= 512;
            if (key == SDLK_RETURN || key == SDLK_SPACE) edges |= 1024;
        }
        if (event.type == SDL_CONTROLLERBUTTONDOWN && controller &&
            event.cbutton.which == SDL_JoystickInstanceID(SDL_GameControllerGetJoystick(controller))) {
            switch (event.cbutton.button) {
                case SDL_CONTROLLER_BUTTON_A: edges |= 4 | 1024; break;
                case SDL_CONTROLLER_BUTTON_B: case SDL_CONTROLLER_BUTTON_START: edges |= 32; break;
                case SDL_CONTROLLER_BUTTON_X: edges |= 4096; break;
                case SDL_CONTROLLER_BUTTON_Y: edges |= 8; break;
                case SDL_CONTROLLER_BUTTON_DPAD_UP: edges |= 64; break;
                case SDL_CONTROLLER_BUTTON_DPAD_DOWN: edges |= 128; break;
                case SDL_CONTROLLER_BUTTON_DPAD_LEFT: edges |= 256; break;
                case SDL_CONTROLLER_BUTTON_DPAD_RIGHT: edges |= 512; break;
                default: break;
            }
        }
    }
    const Uint8 *keys = SDL_GetKeyboardState(NULL);
    int left = keys[SDL_SCANCODE_A] || keys[SDL_SCANCODE_LEFT];
    int right = keys[SDL_SCANCODE_D] || keys[SDL_SCANCODE_RIGHT];
    if (controller) {
        Sint16 axis = SDL_GameControllerGetAxis(controller, SDL_CONTROLLER_AXIS_LEFTX);
        left |= axis < -10000 || SDL_GameControllerGetButton(controller, SDL_CONTROLLER_BUTTON_DPAD_LEFT);
        right |= axis > 10000 || SDL_GameControllerGetButton(controller, SDL_CONTROLLER_BUTTON_DPAD_RIGHT);
    }
    return edges | left | (right << 1);
}

void pl_click(float *x, float *y) { *x = click_x; *y = click_y; }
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
void pl_gradient(float x, float y, float w, float h, uint32_t top, uint32_t bottom) {
    SDL_Color a = {top >> 24, top >> 16, top >> 8, top};
    SDL_Color b = {bottom >> 24, bottom >> 16, bottom >> 8, bottom};
    SDL_Vertex v[4] = {{{x,y},a,{0,0}}, {{x+w,y},a,{0,0}},
                       {{x+w,y+h},b,{0,0}}, {{x,y+h},b,{0,0}}};
    const int indices[6] = {0,1,2,0,2,3};
    SDL_RenderGeometry(renderer, NULL, v, 4, indices, 6);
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
    /* Flush the logical viewport draws, then read the entire physical backbuffer.
       A NULL read rectangle otherwise clips to the logical viewport and packs
       its pixels at the beginning of the destination surface. */
    int lw, lh;
    SDL_RenderGetLogicalSize(renderer, &lw, &lh);
    int ok = SDL_RenderFlush(renderer) == 0 &&
             SDL_RenderSetLogicalSize(renderer, 0, 0) == 0 &&
             SDL_RenderReadPixels(renderer, NULL, SDL_PIXELFORMAT_RGBA32, surface->pixels,
                                  surface->pitch) == 0;
    if (SDL_RenderSetLogicalSize(renderer, lw, lh) != 0) ok = 0;
    if (ok) ok = SDL_SaveBMP(surface, path) == 0;
    SDL_FreeSurface(surface);
    return ok;
}
void pl_close(void) {
    if (controller) SDL_GameControllerClose(controller);
    controller = NULL;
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
    return 1;
}
void pl_audio_start(void) { SDL_PauseAudioDevice(audio_device, 0); }
uint32_t pl_audio_queued(void) { return SDL_GetQueuedAudioSize(audio_device); }
int pl_audio_queue(const int16_t *samples, uint32_t count) {
    return SDL_QueueAudio(audio_device, samples, count * sizeof(int16_t)) == 0;
}
void pl_audio_close(void) {
    if (audio_device) SDL_CloseAudioDevice(audio_device);
    audio_device = 0;
}
