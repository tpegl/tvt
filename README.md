# TVT = TV Show (and other media) Tracker

## What is this?
If the name doesn't give it away, this is for tracking things you've watched.

Initially it was just for TV shows but I realised that I am hermit so I just watch all of the things and needed to be able to track other things. It functions like the million other tools for doing this but it's a CLI because I'm annoying like that.

## How to use
- Build with `cargo build`
- This will give you an executable called `tvt`
- To add a new show, call `tvt show add -n <show name> -s <number of seasons> -e <number of episodes per seasons as a comma delimited list i.e. -e 12,24,12,8`

As always, running `tvt --help` or `tvt shows --help` will tell you everything you need to know about how to use it.
