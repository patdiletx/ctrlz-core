// Next.js API route support: https://nextjs.org/docs/api-routes/introduction
import { createClient } from '@supabase/supabase-js';

// Initialize Supabase client
const supabaseUrl = process.env.NEXT_PUBLIC_SUPABASE_URL;
const supabaseAnonKey = process.env.NEXT_PUBLIC_SUPABASE_ANON_KEY;

let supabase;
if (supabaseUrl && supabaseAnonKey) {
  supabase = createClient(supabaseUrl, supabaseAnonKey);
}

export default async function handler(req, res) {
  // Only allow POST requests
  if (req.method !== 'POST') {
    return res.status(405).json({ 
      success: false, 
      message: 'Method not allowed. Use POST.' 
    });
  }

  const { email } = req.body;

  // Basic email validation
  if (!email || !email.includes('@')) {
    return res.status(400).json({ 
      success: false, 
      message: 'Valid email is required.' 
    });
  }

  try {
    // If Supabase is configured, use it. Otherwise, fall back to file storage
    if (supabase) {
      // Check if email already exists
      const { data: existingSubscribers, error: fetchError } = await supabase
        .from('subscribers')
        .select('email')
        .eq('email', email)
        .limit(1);

      if (fetchError) {
        console.error('Supabase fetch error:', fetchError);
        return res.status(500).json({
          success: false,
          message: 'An error occurred while processing your subscription. Please try again.'
        });
      }

      // If email already exists, return success without duplicating
      if (existingSubscribers && existingSubscribers.length > 0) {
        // Redirect to thanks page
        return res.status(200).json({
          success: true,
          redirect: '/thanks',
          message: 'Email already subscribed. Thank you!'
        });
      }

      // Insert new subscriber
      const { data, error } = await supabase
        .from('subscribers')
        .insert([
          { 
            email: email,
            created_at: new Date().toISOString()
          }
        ]);

      if (error) {
        console.error('Supabase insert error:', error);
        return res.status(500).json({
          success: false,
          message: 'An error occurred while processing your subscription. Please try again.'
        });
      }

      // Simulate sending welcome email
      console.log(`Welcome email would be sent to: ${email}`);
      
      // Return success response with redirect
      return res.status(200).json({
        success: true,
        redirect: '/thanks',
        message: 'Successfully subscribed to CtrlZ early access!'
      });
    } else {
      // Fallback to file storage if Supabase is not configured
      console.warn('Supabase not configured. Using file storage as fallback.');
      
      const fs = require('fs').promises;
      const path = require('path');
      
      // Create data directory if it doesn't exist
      const dataDir = path.join(process.cwd(), 'data');
      try {
        await fs.access(dataDir);
      } catch {
        await fs.mkdir(dataDir, { recursive: true });
      }

      // Create or append to subscribers file
      const filePath = path.join(dataDir, 'subscribers.txt');
      const timestamp = new Date().toISOString();
      const entry = `${timestamp} - ${email}\n`;
      
      await fs.appendFile(filePath, entry);

      // Simulate sending welcome email
      console.log(`Welcome email would be sent to: ${email}`);

      // Return success response with redirect
      return res.status(200).json({
        success: true,
        redirect: '/thanks',
        message: 'Successfully subscribed to CtrlZ early access!'
      });
    }
  } catch (error) {
    console.error('Subscription error:', error);
    return res.status(500).json({
      success: false,
      message: 'An error occurred while processing your subscription. Please try again.'
    });
  }
}