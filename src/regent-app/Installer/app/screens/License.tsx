import { CARD, Step } from "@/app/ui/Step";
import { Button } from "@/shared/ui/Button";

const MIT = `MIT License

Copyright (c) 2026 Regent33 / Rainer Lacanlale

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`;

/** The text is wrapped at 80 characters; let the window wrap it instead. */
const TEXT = MIT.replace(/([^\n])\n(?=[^\n])/g, "$1 ");

export function License({ onBack, onNext }: { onBack: () => void; onNext: () => void }) {
  return (
    <Step
      title="Free and open source"
      lead="You can use, change and share Regent. It comes with no warranty. The full license is below."
      footer={
        <>
          <Button data-words variant="ghost" onClick={onBack}>
            Back
          </Button>
          <Button onClick={onNext}>Continue</Button>
        </>
      }
    >
      <div className={`${CARD} min-h-0 flex-1 overflow-hidden`}>
        <div
          tabIndex={0}
          role="region"
          aria-label="MIT License text"
          className="soft-ends h-full overflow-y-auto px-5 py-4 text-[13px] leading-[1.6] whitespace-pre-wrap text-text-secondary select-text"
        >
          {TEXT}
        </div>
      </div>
    </Step>
  );
}
