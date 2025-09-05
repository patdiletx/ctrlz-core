import { useState } from 'react';
import { useRouter } from 'next/router';

const EmailCapture = () => {
  const [email, setEmail] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [isSuccess, setIsSuccess] = useState(false);
  const [error, setError] = useState('');
  const router = useRouter();

  const validateEmail = (email) => {
    const re = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
    return re.test(email);
  };

  const handleSubmit = async (e) => {
    e.preventDefault();
    setIsLoading(true);
    setError('');
    setIsSuccess(false);

    // Validate email
    if (!validateEmail(email)) {
      setError('Please enter a valid email address');
      setIsLoading(false);
      return;
    }

    try {
      // Send request to our API route
      const response = await fetch('/api/subscribe', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({ email }),
      });

      const data = await response.json();

      if (response.ok && data.success) {
        // Redirect to thanks page if provided
        if (data.redirect) {
          router.push(data.redirect);
        } else {
          setIsSuccess(true);
          setEmail('');
        }
      } else {
        setError(data.message || 'An error occurred. Please try again.');
      }
    } catch (err) {
      setError('Network error. Please check your connection and try again.');
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="email-capture">
      {isSuccess ? (
        <div className="success-message">
          <h3>Thank you for subscribing!</h3>
          <p>You&apos;ll receive updates about CtrlZ early access.</p>
        </div>
      ) : (
        <form onSubmit={handleSubmit} className="email-form">
          <div className="form-group">
            <input
              type="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              placeholder="Enter your email"
              disabled={isLoading}
              className="email-input"
            />
            <button 
              type="submit" 
              disabled={isLoading || !email}
              className="submit-button"
            >
              {isLoading ? 'Processing...' : 'Get Early Access'}
            </button>
          </div>
          {error && <div className="error-message">{error}</div>}
        </form>
      )}
      
      <style jsx>{`
        .email-capture {
          max-width: 500px;
          margin: 0 auto;
          padding: 20px;
        }
        
        .email-form {
          display: flex;
          flex-direction: column;
          gap: 15px;
        }
        
        .form-group {
          display: flex;
          gap: 10px;
        }
        
        .email-input {
          flex: 1;
          padding: 12px 16px;
          border: 1px solid #444;
          border-radius: 4px;
          background: #262626;
          color: #d4d4d4;
          font-size: 16px;
        }
        
        .email-input:focus {
          outline: none;
          border-color: #569cd6;
        }
        
        .submit-button {
          padding: 12px 20px;
          background: linear-gradient(90deg, #4ec9b0, #569cd6);
          color: #0f0f10;
          border: none;
          border-radius: 4px;
          font-weight: 600;
          cursor: pointer;
          transition: opacity 0.2s;
        }
        
        .submit-button:disabled {
          opacity: 0.6;
          cursor: not-allowed;
        }
        
        .submit-button:hover:not(:disabled) {
          opacity: 0.9;
        }
        
        .error-message {
          color: #f48771;
          font-size: 14px;
          padding: 5px 0;
        }
        
        .success-message {
          text-align: center;
          padding: 30px 20px;
          background: rgba(78, 201, 176, 0.1);
          border-radius: 4px;
          border: 1px solid #4ec9b0;
        }
        
        .success-message h3 {
          margin: 0 0 10px 0;
          color: #4ec9b0;
        }
        
        .success-message p {
          margin: 0;
          color: #ccc;
        }
        
        @media (max-width: 768px) {
          .form-group {
            flex-direction: column;
          }
        }
      `}</style>
    </div>
  );
};

export default EmailCapture;