# 2D Physics Engine

This is a basic physics engine that I'm working on in order to better learn rust and how physics engines work.

It uses rust's `macroquad` library for the graphics backend alongside `egui-macroquad` for UI, and the `hecs` crate as an ECS library.

Keep in mind that this project is still in early development, and more features are soon to come!

# **Examples at the bottom vvv**

## How to build

The project uses cargo to build:

`cargo build`

On some systems you may need to run with the MSVC build tools added to path, or by running `cargo build` from the developer powershell / cmd.

To run:

`cargo run`

## Usage

Settings for new objects and global world properties can be found in the respective panels in the top right. 

To launch a new sphere, hold `Space` and move the mouse to set the velocity. Release to spawn it in.

To pause and unpause the simulation, toggle the `P` key or `Freeze` / `Unfreeze` button in the world properties.

To remove all entities, use `CTRL + R`, or alternatively use the `Remove All` button.

## Example Videos

- [Example 01](https://youtu.be/bEwmZNX5u9c?si=ehESEbDd_RJoBUec)
- [Example 02 (latest version)](https://youtu.be/LweysoiIp0U?si=5-4PvWFTpVW3zRb9)

### Thanks for checking out my project! <3
