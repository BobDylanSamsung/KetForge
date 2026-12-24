import { useEffect, useRef, useState } from "react";

const FEEDBACK_DURATION = 1600;

/** Shows the Python equivalent of the circuit, ready to copy. */
export function CodePanel({ code }: { code: string }) {
  const pre = useRef<HTMLPreElement>(null);
  const [feedback, setFeedback] = useState<string>();

  useEffect(() => {
    if (!feedback) return;
    const timer = setTimeout(() => setFeedback(undefined), FEEDBACK_DURATION);
    return () => clearTimeout(timer);
  }, [feedback]);

  async function copy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(code);
      setFeedback("Copied");
    } catch {
      // Browsers can refuse clipboard access, so leave the code selected for a manual copy.
      if (pre.current) window.getSelection()?.selectAllChildren(pre.current);
      setFeedback("Selected, not copied");
    }
  }

  return (
    <section aria-labelledby="code-heading">
      <div className="code-heading">
        <h2 id="code-heading">The same circuit in Python</h2>
        <button type="button" onClick={copy}>
          {feedback ?? "Copy"}
        </button>
      </div>
      {/* biome-ignore lint/a11y/noNoninteractiveTabindex: scrolling by keyboard needs focus. */}
      <pre ref={pre} tabIndex={0}>
        {code}
      </pre>
    </section>
  );
}
