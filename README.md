# genact-colcon

A `colcon` module for [genact](https://github.com/svenstaro/genact), the nonsense
activity generator. It pretends to run `colcon build` on a ROS 2 workspace.
Nothing is built.

    Starting >>> nav2_util
    Finished <<< tf2_ros [8.42s]
    Starting >>> rclcpp_action
    [14.2s] [5/42 complete] [4 ongoing] [nav2_util:31% - 3.1s] ...

This repo holds only the module. genact itself is a dependency that follows the
default branch of its own repo.

## Install

    cargo install --git https://github.com/riccardo-enr/genact-colcon

Run it again with `--force` to pick up a newer genact.

## Use

    genact-colcon                          # colcon builds until Ctrl-C
    genact-colcon -s 5                     # five times faster
    genact-colcon -m cargo -m cc           # mix in modules of genact
    genact-colcon --exit-after-modules 1   # stop after one build

## License

MIT
