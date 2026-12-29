import React, { FunctionComponent } from 'react';
import { makeStyles } from 'tss-react/mui';

import Chip from '@mui/material/Chip';

const useStyles = makeStyles()((theme) => ({
  root: {
    display: 'flex',
    flexWrap: 'wrap',
    listStyle: 'none',
    padding: 0,
    margin: 0,
    gap: theme.spacing(1),
  },
}));

const ChipArray: FunctionComponent<{ values: string[] }> = ({ values }) => {
  const { classes } = useStyles();
  return (
    <ul className={classes.root}>
      {values.map((item, index) => (
        <li key={index}>
          <Chip size='small' label={item} />
        </li>
      ))}
    </ul>
  );
};

export default ChipArray;
