/* Exercise the real SDL controller path, not fabricated Rust input masks. */
#include <SDL.h>
#include <assert.h>
#include <stdio.h>
int pl_open(void);
int pl_poll(void);
void pl_close(void);
int main(void) {
    assert(pl_open());
    int index = SDL_JoystickAttachVirtual(SDL_JOYSTICK_TYPE_GAMECONTROLLER,
        SDL_CONTROLLER_AXIS_MAX, SDL_CONTROLLER_BUTTON_MAX, 0);
    assert(index >= 0);
    SDL_Joystick *joy = SDL_JoystickOpen(index);
    assert(joy);
    pl_poll();
    assert(SDL_JoystickSetVirtualButton(joy, SDL_CONTROLLER_BUTTON_A, 1) == 0);
    SDL_JoystickUpdate();
    assert((pl_poll() & (4 | 1024)) == (4 | 1024));
    assert(SDL_JoystickSetVirtualButton(joy, SDL_CONTROLLER_BUTTON_A, 0) == 0);
    assert(SDL_JoystickSetVirtualAxis(joy, SDL_CONTROLLER_AXIS_LEFTX, 24000) == 0);
    SDL_JoystickUpdate();
    assert(pl_poll() & 2);
    assert(SDL_JoystickSetVirtualAxis(joy, SDL_CONTROLLER_AXIS_LEFTX, 0) == 0);
    assert(SDL_JoystickSetVirtualButton(joy, SDL_CONTROLLER_BUTTON_START, 1) == 0);
    SDL_JoystickUpdate();
    assert(pl_poll() & 32);
    assert(SDL_JoystickSetVirtualButton(joy, SDL_CONTROLLER_BUTTON_X, 1) == 0);
    SDL_JoystickUpdate();
    assert(pl_poll() & 4096);
    SDL_JoystickClose(joy);
    assert(SDL_JoystickDetachVirtual(index) == 0);
    assert((pl_poll() & 3) == 0);
    pl_close();
    puts("virtual-controller-qa-passed");
    return 0;
}
