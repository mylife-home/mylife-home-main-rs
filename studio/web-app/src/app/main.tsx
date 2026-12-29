import React from 'react';
import { createRoot } from 'react-dom/client';

import Application from './components/root/application';

createRoot(document.getElementById('content')).render(<Application />);
