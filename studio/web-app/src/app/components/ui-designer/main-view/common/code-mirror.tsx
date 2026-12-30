import { styled } from '@mui/material/styles';
import { Controlled } from 'react-codemirror2';

/** Code editor which fills its parent */
const CodeMirror = styled(Controlled)({
  fontSize: 12,

  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,
});

export default CodeMirror;
