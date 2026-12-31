//! Role: The code samples of the Code Block page.

/// The output of a build.
pub(crate) const BUILD: &str = r"$ pnpm build
> next build

   ▲ Next.js 16.0.0
   Creating an optimized production build ...
 ✓ Compiled successfully in 4.2s
 ✓ Generating static pages (12/12)

Route (app)                Size  First Load JS
┌ ○ /                    1.9 kB         112 kB
├ ○ /_not-found           993 B         103 kB
└ ƒ /api/chat             141 B         102 kB";

/// The output of an install.
pub(crate) const INSTALL: &str = r"$ pnpm add ai @ai-sdk/react zod
Progress: resolved 412, reused 398, downloaded 14, added 14, done
dependencies:
+ @ai-sdk/react 3.0.12
+ ai 6.0.12
+ zod 4.1.12
Done in 2.8s using pnpm v10.18.0";

/// A failure with its stack.
pub(crate) const ERROR: &str = r"TypeError: Cannot read properties of undefined (reading 'map')
    at MessageList (components/message-list.tsx:18:22)
    at renderWithHooks (react-dom.development.js:16305:18)
    at mountIndeterminateComponent (react-dom.development.js:20069:13)";

/// A TypeScript route handler.
pub(crate) const SOURCE: &str = r#"import { streamText } from "ai"

export async function POST(request: Request) {
  const { messages } = await request.json()

  const result = streamText({
    model: "anthropic/claude-sonnet-4.5",
    messages,
  })

  return result.toUIMessageStreamResponse()
}"#;

/// A TSX component with long lines.
pub(crate) const CHAT: &str = r#""use client"

import * as React from "react"
import { useChat } from "@ai-sdk/react"

import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"

export function Chat() {
  const [input, setInput] = React.useState("")
  const { messages, sendMessage, status } = useChat()

  return (
    <div className="flex flex-col gap-4">
      {messages.map((message) => (
        <div key={message.id}>
          {message.parts.map((part, index) =>
            part.type === "text" ? <p key={index}>{part.text}</p> : null
          )}
        </div>
      ))}
      <form
        onSubmit={(event) => {
          event.preventDefault()
          sendMessage({ text: input })
          setInput("")
        }}
      >
        <Input value={input} onChange={(event) => setInput(event.target.value)} placeholder="Ask anything" />
        <Button disabled={status !== "ready"}>Send</Button>
      </form>
    </div>
  )
}"#;

/// The end of a TSX page.
pub(crate) const MIDDLE: &str = r#"  if (!session) {
    redirect("/login")
  }

  const projects = await db.project.findMany({
    where: { ownerId: session.user.id },
    orderBy: { updatedAt: "desc" },
  })

  return <ProjectList projects={projects} />
}"#;

/// A change of a TSX component, as a diff.
pub(crate) const GREETING_DIFF: &str = r#" export function Greeting({ name }: Props) {
-  return <p>Hello, {name}</p>
+  return <p className="text-sm">Hello, {name}!</p>
 }"#;

/// A change with long lines, as a diff.
pub(crate) const PROJECTS_DIFF: &str = r#" export async function GET(request: Request) {
-  const { searchParams } = new URL(request.url, "http://localhost:3000/api/projects?include=owner,members")
+  const { searchParams } = new URL(request.url, process.env.NEXT_PUBLIC_APP_URL ?? request.headers.get("origin") ?? undefined)
+  const include = searchParams.get("include")?.split(",") ?? []
   return Response.json(await getProjects({ include }))
 }"#;

/// A change that is streamed, as a diff.
pub(crate) const SEARCH_DIFF: &str = r#" export function Search() {
   const [query, setQuery] = React.useState("")
-  const results = useSearch(query)
+  const debounced = useDebounce(query, 300)
+  const results = useSearch(debounced)
 
   return <SearchResults results={results} />
 }"#;

/// `package.json`.
pub(crate) const PACKAGE_JSON: &str = r#"{
  "name": "acme-chat",
  "scripts": { "dev": "next dev --turbopack" },
  "dependencies": { "ai": "^6.0.12", "zod": "^4.1.12" }
}"#;

/// `app/globals.css`.
pub(crate) const GLOBALS_CSS: &str = r#"@import "tailwindcss";

:root {
  --radius: 0.625rem;
}"#;

/// `main.py`.
pub(crate) const MAIN_PY: &str = r#"def greet(name: str) -> str:
    return f"Hello, {name}!""#;

/// The output of a test run, with the escapes of its colors.
pub(crate) const TEST_OUTPUT: &str = "$ pnpm test\n\
\x1b[32m✓\x1b[39m src/format.test.ts \x1b[2m(4 tests)\x1b[22m\n\
\x1b[31m✗\x1b[39m src/stream.test.ts \x1b[2m(3 tests | 1 failed)\x1b[22m\n\
\n\
Tests  \x1b[31m1 failed\x1b[39m | \x1b[32m6 passed\x1b[39m (7)";

/// A hook an assistant answers with.
pub(crate) const USE_DEBOUNCE: &str = r"export function useDebounce<T>(value: T, delay = 300) {
  const [debounced, setDebounced] = React.useState(value)

  React.useEffect(() => {
    const timeout = setTimeout(() => setDebounced(value), delay)
    return () => clearTimeout(timeout)
  }, [value, delay])

  return debounced
}";
