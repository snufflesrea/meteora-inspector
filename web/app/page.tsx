"use client";

import { useEffect, useRef, useState } from "react";

export default function Home() {
  const [title, setTitle] = useState("Analysis Report");
  const [author, setAuthor] = useState("");
  const [organization, setOrganization] = useState("");
  const [reportDate, setReportDate] = useState(new Date().toISOString().slice(0, 10));
  const [analysis, setAnalysis] = useState("");
  const [signer, setSigner] = useState("");
  const [signatureData, setSignatureData] = useState("");
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const drawing = useRef(false);
  const hasInk = useRef(false);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.lineWidth = 2.2;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    ctx.strokeStyle = "#172033";
  }, []);

  function pointFromEvent(e: React.PointerEvent<HTMLCanvasElement>) {
    const canvas = canvasRef.current!;
    const rect = canvas.getBoundingClientRect();
    return {
      x: (e.clientX - rect.left) * (canvas.width / rect.width),
      y: (e.clientY - rect.top) * (canvas.height / rect.height),
    };
  }

  function startDrawing(e: React.PointerEvent<HTMLCanvasElement>) {
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx) return;
    drawing.current = true;
    canvas.setPointerCapture(e.pointerId);
    const p = pointFromEvent(e);
    ctx.beginPath();
    ctx.moveTo(p.x, p.y);
  }

  function draw(e: React.PointerEvent<HTMLCanvasElement>) {
    if (!drawing.current) return;
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx) return;
    const p = pointFromEvent(e);
    ctx.lineTo(p.x, p.y);
    ctx.stroke();
    hasInk.current = true;
  }

  function stopDrawing() {
    if (!drawing.current) return;
    drawing.current = false;
    const canvas = canvasRef.current;
    if (canvas && hasInk.current) setSignatureData(canvas.toDataURL("image/png"));
  }

  function clearSignature() {
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx) return;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    hasInk.current = false;
    setSignatureData("");
  }

  function printReport() {
    if (hasInk.current && canvasRef.current) {
      setSignatureData(canvasRef.current.toDataURL("image/png"));
    }
    window.setTimeout(() => window.print(), 50);
  }

  const displayDate = reportDate
    ? new Date(`${reportDate}T00:00:00`).toLocaleDateString(undefined, {
        year: "numeric", month: "long", day: "numeric",
      })
    : "";

  return (
    <main className="app-shell">
      <header className="topbar no-print">
        <div className="brand">
          <div className="brand-mark">A</div>
          <div>
            <div className="brand-name">Analysis Print Studio</div>
            <div className="brand-subtitle">Prepare · Review · Sign · Print</div>
          </div>
        </div>
        <button className="primary-button" onClick={printReport}>
          <span aria-hidden="true">↗</span> Print / Save PDF
        </button>
      </header>

      <div className="workspace">
        <aside className="editor-panel no-print">
          <div className="panel-heading">
            <div>
              <p className="eyebrow">REPORT BUILDER</p>
              <h1>Set up your report</h1>
            </div>
            <span className="step-chip">01 / 01</span>
          </div>

          <section className="form-section">
            <h2>Report details</h2>
            <label>
              Report title
              <input value={title} onChange={(e) => setTitle(e.target.value)} placeholder="e.g. Security Analysis" />
            </label>
            <div className="field-grid">
              <label>
                Prepared by
                <input value={author} onChange={(e) => setAuthor(e.target.value)} placeholder="Your name" />
              </label>
              <label>
                Date
                <input type="date" value={reportDate} onChange={(e) => setReportDate(e.target.value)} />
              </label>
            </div>
            <label>
              Organization <span className="optional">Optional</span>
              <input value={organization} onChange={(e) => setOrganization(e.target.value)} placeholder="Company or project name" />
            </label>
          </section>

          <section className="form-section">
            <div className="section-title-row">
              <h2>Analysis</h2>
              <span className="optional">{analysis.length.toLocaleString()} characters</span>
            </div>
            <label className="sr-only" htmlFor="analysis">Analysis content</label>
            <textarea
              id="analysis"
              className="analysis-input"
              value={analysis}
              onChange={(e) => setAnalysis(e.target.value)}
              placeholder={"Paste your analysis here…\n\nYou can use plain text and separate paragraphs with a blank line."}
              spellCheck
            />
            <p className="helper-text">Paragraph breaks are preserved in the printable report.</p>
          </section>

          <section className="form-section signature-editor">
            <div className="section-title-row">
              <h2>Signature</h2>
              <button className="text-button" type="button" onClick={clearSignature}>Clear signature</button>
            </div>
            <label>
              Signatory name
              <input value={signer} onChange={(e) => setSigner(e.target.value)} placeholder="Name of person signing" />
            </label>
            <div className="signature-pad-wrap">
              <canvas
                ref={canvasRef}
                width={720}
                height={190}
                className="signature-pad"
                onPointerDown={startDrawing}
                onPointerMove={draw}
                onPointerUp={stopDrawing}
                onPointerCancel={stopDrawing}
                onPointerLeave={stopDrawing}
                aria-label="Draw your signature here"
              />
              {!signatureData && !hasInk.current && <span className="signature-placeholder">Draw your signature here</span>}
            </div>
            <p className="helper-text">Use your mouse, trackpad, stylus, or finger.</p>
          </section>

          <div className="editor-footer">
            <button className="primary-button full-width" onClick={printReport}>Print report <span aria-hidden="true">→</span></button>
            <p>In the print dialog, choose “Save as PDF” to create a PDF copy.</p>
          </div>
        </aside>

        <section className="preview-area">
          <div className="preview-toolbar no-print">
            <div>
              <span className="preview-dot" />
              <span>LIVE PREVIEW</span>
            </div>
            <span className="paper-label">A4 · PORTRAIT</span>
          </div>

          <article className="paper" aria-label="Printable report preview">
            <div className="paper-accent" />
            <div className="document-content">
              <div className="document-kicker">{organization || "ANALYSIS DOCUMENT"}</div>
              <h1 className="document-title">{title || "Untitled report"}</h1>
              <div className="document-meta">
                {author && <span>Prepared by <strong>{author}</strong></span>}
                {author && displayDate && <i />}
                {displayDate && <span>{displayDate}</span>}
              </div>
              <div className="document-rule" />
              <div className="analysis-copy">
                {analysis.trim()
                  ? analysis.split(/\n\s*\n/).map((paragraph, index) => (
                      <p key={index}>{paragraph}</p>
                    ))
                  : <p className="empty-copy">Your analysis will appear here. Add your content in the editor to build the report.</p>}
              </div>

              <div className="approval-block">
                <div className="approval-heading">SIGN-OFF</div>
                <div className="signature-image-area">
                  {signatureData ? (
                    // eslint-disable-next-line @next/next/no-img-element
                    <img src={signatureData} alt="Handwritten signature" className="signature-image" />
                  ) : (
                    <div className="signature-empty" />
                  )}
                </div>
                <div className="signature-line" />
                <div className="signer-name">{signer || "Signatory name"}</div>
                <div className="signer-caption">Signature</div>
              </div>
              <footer className="document-footer">
                <span>{organization || "Analysis Print Studio"}</span>
                <span>{displayDate}</span>
              </footer>
            </div>
          </article>
          <p className="preview-note no-print">Preview is scaled to fit your screen. Printed output uses an A4 page.</p>
        </section>
      </div>
    </main>
  );
}