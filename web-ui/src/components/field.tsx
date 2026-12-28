import Button from 'react-bootstrap/Button';
import Col from 'react-bootstrap/Col';
import Container from 'react-bootstrap/Container';
import Form from 'react-bootstrap/Form';
import Nav from 'react-bootstrap/Nav';
import NavDropdown from 'react-bootstrap/NavDropdown';
import Navbar from 'react-bootstrap/Navbar';
import React, { useState } from 'react';
import Row from 'react-bootstrap/Row';
import { css } from '@emotion/react';

export interface FieldProps {
  id: string;
  label: string;
  placeholder: string;
  enabled: boolean;
  //  onChange: (event: React.ChangeEvent<HTMLInputElement>) => void;
  children: ReactNode;
}

export const Field = ({ id, label, placeholder, children }: FieldProps) => {
  const [value, setValue] = useState(null);
  const [enabled, setEnabled] = useState(false);
  return (
    <Form.Group
      controlId={id}
      onChange={(e) => {
        setValue(e.target.value);
      }}
      className="field"
    >
      <Form.Label>{label.toUpperCase()}</Form.Label>
      <Form.Control type="text" placeholder={placeholder} />
    </Form.Group>
  );
};

export default Field;
