use gl::types::*;
use std::ffi::CStr;
use std::ffi::c_char;

pub struct Shader {
    id: GLuint,
}

impl Shader {
    pub fn from_source(source: &CStr, kind: GLenum) -> Result<Shader, String> {
        let id = unsafe { gl::CreateShader(kind) };
        unsafe {
            gl::ShaderSource(id, 1, &source.as_ptr(), std::ptr::null());
            gl::CompileShader(id);
        }

        let mut success: GLint = 0;
        unsafe {
            gl::GetShaderiv(id, gl::COMPILE_STATUS, &mut success);
        }

        if success == 0 {
            let len = unsafe {
                let mut len: GLint = 0;
                gl::GetShaderiv(id, gl::INFO_LOG_LENGTH, &mut len);
                len
            };
            let msg = unsafe {
                let mut buffer: Vec<c_char> = Vec::with_capacity(len as usize);
                gl::GetShaderInfoLog(id, len, std::ptr::null_mut(), buffer.as_mut_ptr());
                buffer.set_len(len as usize);
                String::from_utf8_unchecked(buffer.into_iter().map(|c| c as u8).collect())
            };
            unsafe { gl::DeleteShader(id) };
            return Err(msg);
        }

        Ok(Shader { id })
    }

    pub fn id(&self) -> GLuint {
        self.id
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe { gl::DeleteShader(self.id) };
    }
}

pub struct Program {
    id: GLuint,
}

impl Program {
    pub fn new(shaders: &[Shader]) -> Result<Program, String> {
        let id = unsafe { gl::CreateProgram() };
        for shader in shaders {
            unsafe { gl::AttachShader(id, shader.id()) };
        }
        unsafe { gl::LinkProgram(id) };

        let mut success: GLint = 0;
        unsafe {
            gl::GetProgramiv(id, gl::LINK_STATUS, &mut success);
        }

        if success == 0 {
            let len = unsafe {
                let mut len: GLint = 0;
                gl::GetProgramiv(id, gl::INFO_LOG_LENGTH, &mut len);
                len
            };
            let msg = unsafe {
                let mut buffer: Vec<c_char> = Vec::with_capacity(len as usize);
                gl::GetProgramInfoLog(id, len, std::ptr::null_mut(), buffer.as_mut_ptr());
                buffer.set_len(len as usize);
                String::from_utf8_unchecked(buffer.into_iter().map(|c| c as u8).collect())
            };
            unsafe { gl::DeleteProgram(id) };
            return Err(msg);
        }

        Ok(Program { id })
    }

    pub fn id(&self) -> GLuint {
        self.id
    }

    pub fn use_program(&self) {
        unsafe { gl::UseProgram(self.id) };
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        unsafe { gl::DeleteProgram(self.id) };
    }
}
