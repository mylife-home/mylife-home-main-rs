import React, { FunctionComponent, useMemo } from 'react';
import { makeStyles } from 'tss-react/mui';
import { Transition } from 'react-transition-group'; // used by material-ui
import Typography from '@mui/material/Typography';

const useStyles = makeStyles()((theme) => ({
  separator: {
    height: theme.spacing(8),
  },
}));

export const DialogText: FunctionComponent<{ value?: string; }> = ({ value }) => {
  const lines = useMemo(() => (value ||'').split('\n'), [value]);
  return (
    <>
      {lines.map((line, index) => (
        <Typography gutterBottom key={`${index}-${line}`}>
          {line.replace(/ /g, '\u00a0')}
        </Typography>
      ))}
    </>
  );
};

export type TransitionProps = Transition<HTMLElement>['props'];

export const DialogSeparator: FunctionComponent = () => {
  const { classes } = useStyles();
  return (
    <div className={classes.separator} />
  );
};
