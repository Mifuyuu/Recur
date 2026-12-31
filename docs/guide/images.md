# Images

Images can come from files in your project, from the internet, or from the user.

```tsx
import photo from "./photo.jpg";

<img src={photo} alt="The sea in the morning" width={320} />
```

- You can use `.png`, `.jpg` and `.jpeg` files, which become part of the app when you build it.
- Recur decodes an image to the size it is shown at, not to the full size of the file.
- All images together stay under a memory limit. The default is 24 MB.
- If the images on the screen would go over the limit, Recur lowers their resolution instead of using more memory.
- If an image needs more than the limit when the app opens, the compiler reports an error.

## Images from the internet and from the user

```json
{ "permissions": ["network:https://img.example.com", "dialog:open", "files:read", "files:write"] }
```

```tsx
import { deleteFile, keepImage, openImage } from "recur";

<img src="https://img.example.com/cat.jpg" alt="A cat" onLoad={() => setReady(true)} onError={(e) => setProblem(e.message)} />

openImage({
  onDone: (image) => setPhoto(image.src),        // also has name, width and height
  onError: (e) => setProblem(e.message),         // code is "cancelled" if the user cancels
});

keepImage(image.src, "photos/1", { onDone: (src) => setPhoto(src), onError: (e) => setProblem(e.message) });
deleteFile("photos/1", { onError: (e) => setProblem(e.message) });
```

| `src` | Where it comes from | Permission |
|---|---|---|
| `photo` from an `import` | Part of the app | None |
| `https://...` | A server | `network:` for that server and for any server it redirects to |
| `image.src` | `openImage` lets the user pick one image. **It works until the app closes** | `dialog:open` |
| `app:photos/1` | A file in the app's folder | `files:read` |

- **To keep an image for next time**, use `keepImage(src, name, { })`. It makes a copy in the app's folder and gives you back `app:name`. It also works for images from the internet. You need `files:read` and `files:write`.
- **Formats:** JPEG (rotated the way the camera was held), PNG and still WebP. Recur looks at the contents of the file, not at its name.
- **The app does not learn where the user's file is.** It gets only the file's name and the image.
- **`onLoad`** runs once the file has arrived and its size is known. If the file is damaged inside, that shows up while drawing, and `onError` comes later.
- **Without `width` and `height`**, the box grows when the image arrives. To keep the page from jumping, set a size in CSS.
- **Three images load at a time**, and the rest wait. The same image is loaded once. An image that failed is tried again the next time it is shown, after 3 seconds have passed.
- **Nothing is kept between runs.** Images are loaded again when the app is opened again. If you want them to show without a connection, use `keepImage`.

## Memory and safety of images from outside

- **They share the same `imageMemory` limit** with the images in the app. Loaded files are kept in a temporary file that disappears when the app closes, not in memory.
- **Images are decoded in a separate program that closes right away**, so a file made to do harm cannot crash the app. This helper is limited to 88 MB of memory and 10 seconds, and gets no access to the app's data or window.
- On Linux the helper cannot open other files or use the network. **On Windows the protection is weaker:** it cannot write to the user's files, but if the image decoder really has a vulnerability, it could still read files or use the network. macOS gets the same limits as Linux, but nobody has checked whether all of them hold there.
- The image's server sees the user's IP address, and which images they look at and when, as with a website.
