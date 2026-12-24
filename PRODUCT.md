# NeoFlash

## Platform
Native desktop. Windows first, with macOS and Linux intended. Rust, Iced and cosmic-text. No browser runtime or mandatory network services.

## Writers
Novelists drafting long manuscripts on their own computers. English and Malayalam are the first languages under active test. Writers may use both in one sentence, with independent typefaces and sizes.

## Experience
Follow Hugh Howey's NEO workflows and track upstream feature parity. Refine the interaction details. Keep the page, save state and word count visible while writing. On launch, recover unsaved work first, otherwise return to the last manuscript. Provide quick access to the bookshelf.

## Commitments
Keep manuscripts local and recoverable. Protect text through composition and reflow. Build automated regression coverage and document hands-on input checks. Keep resource usage small: the writer started NeoFlash because Electron, NEO's platform, is bulky and heavy, and wants a program that is light as a feather.

## Library decisions
After the visual walkthroughs, build the working Bookshelf and library model first. Automatically add opened text files to the Bookshelf. Import NEO libraries as separate working copies and leave originals untouched. Follow the [delivery process](docs/superpowers/README.md) and [terminology register](docs/terminology.md).
