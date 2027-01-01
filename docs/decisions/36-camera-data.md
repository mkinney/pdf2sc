## #36 - What a camera wrote into a photo is not saved with the work

**Proposed** with the pull request for #36. It concerns private data and the format, so the owner decides.

- **The saved work holds the picture and which way is up, and not the rest**: no place, time, name of the camera, comment or small preview, and nothing that hangs behind the end of the picture, such as the film of a phone.
- **What stays is a list, and everything else goes**, known or not: the picture's own data, its colors (with a color profile), the frames of a moving picture. Of Exif one number stays, which way is up.
- **The pixels are not touched.** The data of the picture is copied as it is, not drawn again. In AVIF and HEIC nothing may move, so what goes there is overwritten with zeros.
- **AVIF and HEIC: only bytes that belong to the picture stay.** That is the main picture, its tiles, what is shown with it (how clear it is, a brighter form), its small preview, and the frames of a moving one. Each other byte of the data becomes zero, whether the file names it or not. Something that says it is a picture and begins as Exif or XMP is a note. The boxes around the data have a list for each level (`STAY` in `only-boxes.js`): one that is not in it becomes empty at its place, and a track of a film that is no picture goes as a whole.
- **A BMP is written again** from its headers, its color table and its pixels. What stands between them, behind them, in the bytes that fill up a row or beyond the width of a row goes.
- **`work.drawing.sha256` stays the hash of the person's own file**, so that the sizes and the photo on the disk still find each other. The changed picture has its own hash in the wrapper, `picture_sha256`, an optional field within version 1.
- **When it does not work, nothing is saved in silence**: a file of which the page is not sure where the picture ends is not saved. Else the page has the browser open the result first and compares its size. If that fails, it says so and offers to save only the sizes.

**Why.** Who sends the file to somebody would send the place of their workshop or home with it, and the page would not have said so.

**Dropped.**
- Drawing the picture again as PNG: larger, and other bytes in each browser.
- Leaving it out when the photo is opened, and giving the hash of what is left: files of sizes from before would not find their photo, and each later change of the list would change all hashes.
- A question to the person: nobody needs these data to work on a drawing.

**What stays all the same.** The color profile, which can name a screen or a program. In AVIF and HEIC: further pictures inside the file (a small preview, a depth map), the names of its parts, the times of a moving picture, and what stands inside a box of the list behind its own numbers. A saved work from before #36 holds what it held until it is opened and saved again.

**Cost to change.** Small: `web/page/only-picture.js` and the modules beside it, `only-boxes.js` for AVIF and HEIC and `only-bmp.js`, hold the lists.
