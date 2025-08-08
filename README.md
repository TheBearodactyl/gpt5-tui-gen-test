# GPT-5 generated editor for doing stuff to my site

I saw Theo's video on GPT-5
I did not believe what he was saying, so I decided to test this thing out for myself, and holy shit is this scary.
This entire app was generated in 1 message by the new GPT-5 model on
the OpenAI website and it only had *12* errors just from copy-pasting without any modifications
I only had to rewrite one method. That's it
All the others were just small oversights

I do not take any credit for the creation of this app, nor do I want to, and therefore it is not under any license
This is only up on my GitHub because I think it's straight up mind-boggling how good it did without needing any further instruction

The prompt is below, it took me about 2 minutes to type out (it's probably really bad lmfao):

```
Using Rust with the `ratatui` TUI crate, please generate me a TUI interface for manipulating data on my website with an extremely intuitive and user friendly interface

My current process is as follows:
Download the JSON file for the type of data I want to change from the latest release tag on my websites repo (it can be one of `books.json`, `games.json`, `reviews.json`, `projects.json`)
Open it in a text editor
Make any changes I need to (i most often add or edit books, but I sometimes remove them)
Go back to the github UI for the latest release
Press edit
Delete the old version of whichever piece of data i chose in step 1
Upload the new version in place of that asset

Here's the structure of each one in the form of TS interfaces:

export interface Book {
    id: string | number;
    title: string;
    author: string;
    genres: string[];
    tags: string[];
    rating: number;
    status: string;
    description: string;
    myThoughts: string;
    links?: { title: string; url: string }[];
    coverImage: string;
    explicit: boolean;
    color?: string;
}

export interface Review {
    chapter: number;
    description: string;
    rating: number;
    thoughts?: string;
}

export interface Project {
    name: string;
    description: string;
    tags?: string[];
    source: string;
    coverImage?: string;
    installCommand?: string;
}

export interface Game {
    id: string | number;
    title: string;
    developer: string;
    genres: string[];
    tags: string[];
    rating: number;
    status: string;
    description: string;
    myThoughts: string;
    links?: { title: string; url: string }[];
    coverImage?: string;
    explicit: boolean;
    percent: number;
}

Each json file has an array of one of the above types

I'd like this TUI to have a different view for manipulating each type
It should have buttons for each `json` file to:
1. pull/download the latest version of that release from the github repo
2. replace the current version of that release with the version made via this TUI within the same release (e.g. i could choose to edit `books.json`, add a new book, save it, select the "Push" button on the main interface for `books.json`, then i could go look at the release on the repo and see that the version on github is the one I just pushed)
3. Edit the local version as raw text
4. (this is the most important one) Edit the local version with the tailor made TUI for that specific data structure

It should be a complete implementation, with robust error handling, good performance, and high modularity. It should also be separated into multiple files to keep the codebase clean.

If you think a crate would make the implementation better in any way, feel free to add it, i do not mind adding dependencies
```
