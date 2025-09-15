# Repository File Structure

This document outlines the structure of this repository. We expect any new additions/modifications to the repository to adhere to this structure.

## File Structure

```
ASLabs.Raffle.FrontEnd
│─── README.md
│─── package.-lock.json
|─── package.json
|─── .gitignore
|─── tsconfig.json
│
└─── node_modules
└─── public
└─── src
│   │   App.tsx
│   │   index.tsx
│   │   index.css
│   │
│   └─── Theme
│       │─── theme.tsx
│   └─── Components
│       │─── Shared
|               │─── SharedComponent1
│                       ─── index.tsx
│                       ─── SharedComponent1.css
│                       ─── SharedComponent1.test.tsx
│       │─── Component1
│               │─── index.tsx
│               │─── Component1.css
│               │─── Component1.test.tsx
│   └─── Hooks
│       │─── Hook1.ts
│       │─── Hook2.ts
|   └─── Media**
│       │─── Image1.jpg
│       │─── Image2.svg
```

\*\* This folder should not be used as the primary location to store media assets, those should ideally be placed in cloud storage.
