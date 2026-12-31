import { FunctionComponent, useEffect, useRef, useState } from 'react';
import { useSelector } from 'react-redux';
import { keyframes, styled } from '@mui/material/styles';

import { AppState } from '../../store/types';
import { getState } from '../../store/online-components-view/selectors';

const FLASH_DURATION = 500; // ms

const flash = keyframes({
  '25%, 50%': {
    backgroundColor: 'rgba(0,0,0,0.5)',
  },
});

const Value = styled('span', { shouldForwardProp: prop => prop !== 'flashing' })<{ flashing: boolean }>(({ flashing }) => ({
  animation: flashing ? `${flash} ${FLASH_DURATION}ms` : undefined,
}));

/** Current value of a state, flashes when it changes */
const StateValue: FunctionComponent<{ component: string; name: string }> = ({ component, name }) => {
  const value = useSelector((state: AppState) => formatValue(getState(state, `${component}:${name}`)?.value));
  const flashing = useFlashOnUpdate(value);

  return <Value flashing={flashing}>{value}</Value>;
};

export default StateValue;

function formatValue(value: any) {
  return JSON.stringify(value) ?? '-'; // not received yet
}

function useFlashOnUpdate(value: string) {
  const [flashing, setFlashing] = useState(false);
  const previousRef = useRef(value);

  useEffect(() => {
    if (previousRef.current === value) {
      return;
    }

    previousRef.current = value;
    setFlashing(true);
    const timer = setTimeout(() => setFlashing(false), FLASH_DURATION);
    return () => clearTimeout(timer);
  }, [value]);

  return flashing;
}
