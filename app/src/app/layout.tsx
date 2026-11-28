import type { Metadata } from 'next';
import './globals.css';

export const metadata: Metadata = {
  title: 'EqubChain',
  description: 'Your Equb, with nothing hidden.',
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
