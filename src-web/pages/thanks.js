import Head from 'next/head';
import Link from 'next/link';

export default function Thanks() {
  return (
    <div className="container">
      <Head>
        <title>Thank You for Subscribing | CtrlZ</title>
        <meta name="description" content="Thank you for subscribing to CtrlZ early access" />
      </Head>

      <main className="main">
        <div className="thanks-card">
          <div className="checkmark">✓</div>
          <h1 className="title">Thank You for Subscribing!</h1>
          <p className="description">
            You've been added to our early access list. We'll notify you as soon as CtrlZ is ready for you to try.
          </p>
          <div className="benefits">
            <h2>What to Expect</h2>
            <ul>
              <li>Priority access to the CtrlZ beta program</li>
              <li>Exclusive updates on features and development progress</li>
              <li>Opportunity to shape the product with your feedback</li>
            </ul>
          </div>
          <div className="cta-section">
            <Link href="/" className="button primary">
              Back to Homepage
            </Link>
            <a 
              href="https://github.com/patdiletx/ctrlzweb" 
              target="_blank" 
              rel="noopener noreferrer"
              className="button secondary"
            >
              View on GitHub
            </a>
          </div>
        </div>
      </main>

      <style jsx>{`
        .container {
          min-height: 100vh;
          display: flex;
          flex-direction: column;
          justify-content: center;
          align-items: center;
          padding: 2rem;
          background-color: #0f0f10;
          color: #e0e0e0;
          font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, 'Open Sans', 'Helvetica Neue', sans-serif;
        }

        .main {
          flex: 1;
          display: flex;
          flex-direction: column;
          justify-content: center;
          align-items: center;
          width: 100%;
          max-width: 800px;
        }

        .thanks-card {
          background-color: #1a1a1d;
          border-radius: 8px;
          padding: 3rem;
          text-align: center;
          box-shadow: 0 10px 30px rgba(0, 0, 0, 0.3);
          border: 1px solid #252529;
          width: 100%;
        }

        .checkmark {
          font-size: 4rem;
          color: #4ec9b0;
          margin-bottom: 1rem;
        }

        .title {
          font-size: 2.5rem;
          font-weight: 700;
          margin-bottom: 1rem;
          background: linear-gradient(90deg, #4ec9b0, #569cd6);
          -webkit-background-clip: text;
          -webkit-text-fill-color: transparent;
          background-clip: text;
        }

        .description {
          font-size: 1.2rem;
          color: #a0a0a0;
          margin-bottom: 2rem;
          line-height: 1.6;
        }

        .benefits {
          background-color: #252529;
          border-radius: 8px;
          padding: 1.5rem;
          margin: 2rem 0;
          text-align: left;
        }

        .benefits h2 {
          font-size: 1.5rem;
          margin-bottom: 1rem;
          color: #569cd6;
        }

        .benefits ul {
          list-style: none;
          padding: 0;
        }

        .benefits li {
          padding: 0.5rem 0;
          position: relative;
          padding-left: 1.5rem;
        }

        .benefits li:before {
          content: "✓";
          color: #4ec9b0;
          position: absolute;
          left: 0;
        }

        .cta-section {
          display: flex;
          gap: 1rem;
          justify-content: center;
          flex-wrap: wrap;
          margin-top: 2rem;
        }

        .button {
          display: inline-block;
          padding: 1rem 2rem;
          border-radius: 6px;
          text-decoration: none;
          font-weight: 600;
          transition: all 0.3s ease;
          border: none;
          cursor: pointer;
          font-size: 1rem;
        }

        .primary {
          background: linear-gradient(90deg, #4ec9b0, #569cd6);
          color: #0f0f10;
        }

        .primary:hover {
          transform: translateY(-3px);
          box-shadow: 0 5px 15px rgba(78, 201, 176, 0.4);
        }

        .secondary {
          background-color: transparent;
          color: #569cd6;
          border: 1px solid #569cd6;
        }

        .secondary:hover {
          background-color: rgba(86, 156, 214, 0.1);
          transform: translateY(-3px);
        }

        @media (max-width: 768px) {
          .thanks-card {
            padding: 2rem;
          }

          .title {
            font-size: 2rem;
          }

          .cta-section {
            flex-direction: column;
            gap: 1rem;
          }

          .button {
            width: 100%;
          }
        }
      `}</style>
    </div>
  );
}